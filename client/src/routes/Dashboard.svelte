<script>
	import { onMount } from 'svelte';
	import { invoke } from '@tauri-apps/api/core';
	import { push } from 'svelte-spa-router';

	let username = 'User';

	onMount(async () => {
		try {
			username = await invoke('device_name');
		} catch {
			username = 'Unknown';
		}
	});

	async function handleLogout() {
		await invoke("logout");
		push('/');
	}
	async function handleFileSharePage() {
		
		push('/file-share');
	}
</script>

<main class="dashboard">
	<h1>Welcome, {username}!</h1>
	<p>You have successfully paired and are now logged in.</p>
	<button on:click={handleLogout}>Logout</button>
	<button on:click={handleFileSharePage}>Share File</button>
</main>

<style>
	.dashboard {
		display: flex;
		flex-direction: column;
		align-items: center;
		justify-content: center;
		height: 100vh;
		background-color: #f0f0f0;
		padding: 2rem;
	}

	h1 {
		font-size: 2rem;
		margin-bottom: 1rem;
		color: #333;
	}

	p {
		font-size: 1rem;
		color: #666;
	}

	button {
		margin-top: 20px;
		padding: 10px 20px;
		font-size: 1rem;
		cursor: pointer;
	}
</style>
