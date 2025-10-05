// Import HashSet to store unique secure tokens
use std::collections::HashSet;

// Import Arc and Mutex to support thread-safe shared mutable access (only Mutex is used here)
use std::sync::Mutex;

/// Represents the authentication state of the app.
///
/// It tracks all valid secure tokens and a flag indicating
/// whether authentication has been validated at least once.
#[derive(Debug)] // Enables printing of AuthState for debugging purposes
pub struct AuthState {
    // A set of valid secure tokens (e.g., from paired Android clients)
    pub secure_tokens: HashSet<String>,

    // Flag that can be used to indicate if at least one token was accepted
    pub validated: bool,
}

impl AuthState {
    /// Creates a new empty `AuthState` instance
    pub fn new() -> Self {
        Self {
            secure_tokens: HashSet::new(), // Starts with no tokens
            validated: false,              // Initially not validated
        }
    }

    /// Adds a secure token to the set and marks the state as validated
    ///
    /// Called when a new client successfully authenticates.
    pub fn add_token(&mut self, token: String) {
        self.secure_tokens.insert(token); // Inserts the token into the set
        self.validated = true;            // Updates the validated flag
    }

    /// Checks whether a given token exists in the list of valid tokens
    ///
    /// Used to authorize future requests from the paired client.
    pub fn is_valid(&self, token: &str) -> bool {
        self.secure_tokens.contains(token) // Returns true if token exists
    }
}

// ------------------------------------------------------------
// 🔐 GLOBAL AUTH STATE INSTANCE (Singleton-style pattern below)
// ------------------------------------------------------------

// Import Lazy for lazy static initialization
// `Lazy` ensures the static variable is initialized safely *only once* at runtime
use once_cell::sync::Lazy;

/// A globally accessible, lazily-initialized, thread-safe `AuthState`
///
/// `Mutex` allows safe concurrent access, and `Lazy` makes sure it is created only once.
/// Example use: `AUTH_STATE.lock().unwrap().add_token(...)`
pub static AUTH_STATE: Lazy<Mutex<AuthState>> = Lazy::new(|| Mutex::new(AuthState::new()));
