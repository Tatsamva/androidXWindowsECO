<script>
	import { onMount, onDestroy } from 'svelte';
	import QRCode from 'qrcode';
	import { invoke } from '@tauri-apps/api/core';
   import { push } from 'svelte-spa-router';

	let qrCanvas;
	let interval;
	let pairChecker;
	let stopped = false;

	async function generateQRCode() {
		if (stopped) return;
		try {
			const payload = await invoke('get_qr_payload');
			if (!payload) {
				stopped = true;
				console.log("✅ QR stopped: already paired.");
				return;
			}
			QRCode.toCanvas(qrCanvas, payload, { width: 256 });
		} catch (e) {
			console.error("QR generation failed:", e);
		}
	}

	async function tryPair() {
		const valid = await invoke('is_paired');
		if (valid) {
			console.log("🎉 Paired successfully");
			 push('/dashboard');
		}
	}

	onMount(() => {
		generateQRCode();
		interval = setInterval(generateQRCode, 20000);
		pairChecker = setInterval(tryPair, 2000);
	});

	onDestroy(() => {
		clearInterval(interval);
		clearInterval(pairChecker);
	});
</script>

<main>
<h2>Scan to Connect</h2>
<canvas bind:this={qrCanvas} class="QRCode"></canvas>
<p>Use the Nexus app on Android to scan and pair.</p>

</main>

<style>
	main {
		display: flex;
		flex-direction: column;
		align-items: center;
		justify-content: center;
		height: 100vh;
		background-color: #111;
		color: white;
	}
	canvas {
		margin-top: 20px;
	}
    .QRCode {
        
        border-radius: 8%;
    }
</style>
