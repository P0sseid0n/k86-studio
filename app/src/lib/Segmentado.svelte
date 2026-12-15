<script>
  // Segmented choice: a gray track, a white indicator sliding to the chosen option.
  // Native radios underneath: the arrows move the choice, Tab enters/leaves the group.
  // opcoes: [{ v, rotulo, aria?, titulo?, fixa?, porque? }]. fixa = unavailable (porque = the reason, on hover and to screen readers).
  // igual: every option as wide as the widest (short labels); false = each one the width of its text.
  // conteudo: optional snippet (o, on) to draw the option instead of the label.
  // escuro: for the dark sidebar and the tray. cheio: takes the whole width. pequeno: lower (the tray).
  import { onMount } from 'svelte';

  let { opcoes, valor, aoEscolher, rotuloId, rotulo, dicaId, desligado = false, igual = true, conteudo,
        escuro = false, cheio = false, pequeno = false } = $props();

  const nome = $props.id();
  let caixa, ind = $state({ x: 0, w: 0 });

  // the options may have different widths: the indicator takes the place and width of the chosen one.
  // fractional values: rounded ones left a hairline of track at the edge of the indicator
  function medir() {
    const l = caixa?.querySelector('label:has(:checked)');
    if (!l) { ind = { x: ind.x, w: 0 }; return; }
    const a = l.getBoundingClientRect(), b = caixa.getBoundingClientRect();
    ind = { x: a.left - b.left - caixa.clientLeft, w: a.width };
  }
  $effect(() => { valor; opcoes; medir(); });
  // measures again when the group changes size: fonts loading, or the screen coming back from hidden
  onMount(() => { const ro = new ResizeObserver(medir); ro.observe(caixa); return () => ro.disconnect(); });
</script>

<div bind:this={caixa} class="seg" class:igual class:escuro class:cheio class:pequeno style="--n: {opcoes.length}; --x: {ind.x}px; --w: {ind.w}px"
     role="radiogroup" aria-labelledby={rotuloId} aria-label={rotulo} aria-describedby={dicaId}>
  <span class="ind" class:vazio={!ind.w} aria-hidden="true"></span>
  {#each opcoes as o (o.v)}
    {@const on = o.v === valor}
    <label title={o.fixa ? o.porque : o.titulo}>
      <input type="radio" name={nome} class="sr-only" checked={on} disabled={desligado || o.fixa} aria-label={o.aria}
             onchange={() => aoEscolher(o.v)}>
      {#if conteudo}{@render conteudo(o, on)}{:else}{o.rotulo}{/if}{#if o.fixa && o.porque}<span class="sr-only">, unavailable: {o.porque}</span>{/if}
    </label>
  {/each}
</div>

<style>
  .seg { position: relative; justify-self: start; flex: none; display: inline-grid; grid-template-columns: repeat(var(--n), auto);
         height: 38px; padding: 3px; border-radius: 8px; background: rgba(15,23,42,.08); }
  .seg.igual { grid-template-columns: repeat(var(--n), 1fr); }
  .ind { position: absolute; top: 3px; bottom: 3px; left: 0; width: var(--w); border-radius: 6px; background: #fff; box-shadow: 0 1px 2px rgba(15,23,42,.14);
         transform: translateX(var(--x)); transition: transform .3s var(--spring), width .3s var(--spring), opacity .2s var(--ease); }
  .ind.vazio { opacity: 0; }
  label { position: relative; display: flex; align-items: center; justify-content: center; gap: 6px; min-width: 32px; padding: 0 12px;
          font-size: 15px; font-weight: 600; color: var(--t-600); white-space: nowrap; cursor: pointer; transition: color .2s var(--ease); }
  label:hover { color: #020617; }
  label:has(:checked) { color: #020617; }
  label:has(:disabled) { color: var(--t-off2); cursor: not-allowed; }
  label:has(:disabled:checked) { color: var(--t-off); cursor: default; }
  label:has(:focus-visible) { outline: 2px solid #020617; outline-offset: -1px; border-radius: 6px; z-index: 1; }
  label { font-variant-numeric: tabular-nums; }

  .cheio { display: grid; width: 100%; }
  /* dark: a faint light track with a hairline edge; the pill stays light */
  .escuro { height: 40px; border-radius: 10px; background: rgba(255,255,255,.07); box-shadow: inset 0 0 0 1px rgba(255,255,255,.12); }
  .escuro .ind { border-radius: 7px; background: #f8fafc; box-shadow: inset 0 -1px 0 #cbd5e1, 0 2px 6px -2px rgba(2,6,23,.6); }
  .escuro label { border-radius: 7px; color: #f8fafc; transition: color .2s var(--ease), background .2s var(--ease); }
  .escuro label:hover:not(:has(:checked)):not(:has(:disabled)) { color: #f8fafc; background: rgba(255,255,255,.06); }
  .escuro label:has(:checked) { color: #020617; }
  .escuro label:has(:disabled) { color: #cbd5e1; }
  .escuro label:has(:disabled:checked) { color: #475569; }
  .escuro label:has(:focus-visible) { outline-color: #f8fafc; }
  .pequeno { height: 34px; }
  .pequeno label { font-size: 14px; }
</style>
