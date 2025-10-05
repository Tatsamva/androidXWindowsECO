<script>
  import Router from 'svelte-spa-router';
  import QRPage from './routes/QRPage.svelte';
  import Dashboard from './routes/Dashboard.svelte';
  import SharedFiles from './routes/ShareFiles.svelte';

  const routes = {
    '/': QRPage,
    '/dashboard': Dashboard,
    '/file-share': SharedFiles
  };
</script>

<Router {routes} />

<style>
  :global(body) {
    margin: 0;
    padding: 0;
    font-family: sans-serif;
  }
</style>
