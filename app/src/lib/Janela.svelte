<script>
  import { onMount } from 'svelte';
  import { getCurrentWindow } from '@tauri-apps/api/window';

  const jan = getCurrentWindow();
  let maximizada = $state(false);

  onMount(() => {
    let sair;
    const ler = async () => (maximizada = await jan.isMaximized());
    ler();
    jan.onResized(ler).then(f => (sair = f));
    return () => sair?.();
  });
</script>

<div class="janela flex">
  <button aria-label="Minimize" title="Minimize" onclick={() => jan.minimize()}>
    <svg viewBox="0 0 20 20" aria-hidden="true"><path d="M5 10h10"/></svg>
  </button>
  <button aria-label={maximizada ? 'Restore' : 'Maximize'} title={maximizada ? 'Restore' : 'Maximize'} onclick={() => jan.toggleMaximize()}>
    <svg viewBox="0 0 20 20" aria-hidden="true">
      {#if maximizada}<path d="M7.5 5.5V5.2c0-.9.7-1.7 1.7-1.7h5.6c.9 0 1.7.8 1.7 1.7v5.6c0 1-.8 1.7-1.7 1.7h-.3"/><rect x="4" y="7.5" width="9" height="9" rx="1.7"/>
      {:else}<rect x="5" y="5" width="10" height="10" rx="1.8"/>{/if}
    </svg>
  </button>
  <button class="fechar" aria-label="Close" title="Close" onclick={() => jan.close()}>
    <svg viewBox="0 0 20 20" aria-hidden="true"><path d="M5.5 5.5l9 9M14.5 5.5l-9 9"/></svg>
  </button>
</div>

<style>
  .janela button { width: 46px; height: 36px; display: grid; place-items: center; color: #334155; transition: background .15s var(--ease), color .15s var(--ease); }
  .janela button:hover { background: rgba(15,23,42,.07); color: #020617; }
  .janela button:active { background: rgba(15,23,42,.12); }
  .janela .fechar:hover { background: #020617; color: #f8fafc; }
  .janela .fechar:active { background: #1e293b; }
  .janela svg { width: 18px; height: 18px; fill: none; stroke: currentColor; stroke-width: 1.5; stroke-linecap: round; stroke-linejoin: round; }
  .janela button:focus-visible { outline-offset: -2px; }
</style>
