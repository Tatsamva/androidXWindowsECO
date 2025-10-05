use windows::{
    Media::Control::{
        GlobalSystemMediaTransportControlsSessionManager,
        GlobalSystemMediaTransportControlsSessionPlaybackStatus,
    },
    Storage::Streams::{IRandomAccessStreamReference, DataReader},
};
use base64;
use std::sync::{Mutex, OnceLock};

#[derive(Clone, Debug, PartialEq)]
pub struct MediaState {
    pub title: String,
    pub is_playing: bool,
    pub current_time: u64,
    pub duration: u64,
    pub thumbnail: String, // Thumbnail URL or empty
}

// Cache for last media state
static LAST_MEDIA_STATE: OnceLock<Mutex<Option<MediaState>>> = OnceLock::new();

pub fn get_current_media_state() -> Option<MediaState> {
    let mgr = GlobalSystemMediaTransportControlsSessionManager::RequestAsync().ok()?.get().ok()?;
    let session = mgr.GetCurrentSession().ok()?;
    let props = session.TryGetMediaPropertiesAsync().ok()?.get().ok()?;
    let playback = session.GetPlaybackInfo().ok()?;
    let timeline = session.GetTimelineProperties().ok()?;

    let title = props.Title().ok()?.to_string();
    let is_playing = playback.PlaybackStatus().ok()? == GlobalSystemMediaTransportControlsSessionPlaybackStatus::Playing;
    let current_time = timeline.Position().ok()?.Duration / 10_000_000;
    let duration = timeline.EndTime().ok()?.Duration / 10_000_000;

    let cache = LAST_MEDIA_STATE.get_or_init(|| Mutex::new(None));
    let mut guard = cache.lock().ok()?;
    let needs_thumb = guard.as_ref().map(|s| s.title.as_str()) != Some(title.as_str());

    let thumbnail = if needs_thumb {
        props.Thumbnail().ok()
            .and_then(get_thumbnail_stream_url)
            .unwrap_or_default()
    } else {
        guard.as_ref().map(|s| s.thumbnail.clone()).unwrap_or_default()
    };

    let new_state = MediaState {
        title: title.clone(),
        is_playing,
        current_time: current_time as u64,
        duration: duration as u64,
        thumbnail: thumbnail.clone(),
    };

    let new_cmp = MediaState {
        current_time: 0,
        ..new_state.clone()
    };
    let old_cmp = guard.as_ref().map(|old| MediaState {
        current_time: 0,
        ..old.clone()
    });

    if old_cmp.as_ref() == Some(&new_cmp) {
        return None;
    }

    *guard = Some(new_state.clone());
    Some(new_state)
}

fn get_thumbnail_stream_url(_thumb_ref: IRandomAccessStreamReference) -> Option<String> {
    // Thumbnail stream has no direct URL, return empty for now.
    // Spotify usually doesn't expose image URLs through GSMTC.
    None // Or use cached/known image URL if available.
}
