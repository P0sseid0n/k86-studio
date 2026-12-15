<script>
  import { onMount } from 'svelte';
  import { S, ui, ack, trocarPerfil, aoEvento, desenho } from './k86.svelte.js';
  import Ack from './Ack.svelte';
  import Segmentado from './Segmentado.svelte';

  const PERFIS = [1, 2, 3, 4].map(v => ({ v, rotulo: v, aria: `Profile ${v}` }));

  let caixa;
  let msg = $state(''), perfilMsg = $state(1), visivel = $state(false);
  const N = { t: 0, resta: 0, inicio: 0, pausado: false };

  const segura = () => caixa?.matches(':hover') || !!caixa?.querySelector(':focus-visible');

  function mostrar(n, mudou) {
    if (!mudou) return;
    perfilMsg = n;
    msg = mudou.n ? `${mudou.n} ${mudou.n === 1 ? 'key changed' : 'keys changed'}` : 'No keys changed';
    visivel = true;
    desenho.atual?.afundar(mudou.teclas, 90);
    N.resta = 4000; rodar();
  }
  function rodar() {
    clearTimeout(N.t); N.inicio = performance.now(); N.pausado = false;
    N.t = setTimeout(esconder, N.resta);
    if (segura()) pausar(); // WCAG 2.2.1
  }
  function pausar() {
    if (!visivel || N.pausado) return;
    clearTimeout(N.t); N.pausado = true;
    N.resta = Math.max(1500, N.resta - (performance.now() - N.inicio));
  }
  function retomar() { if (N.pausado && !segura()) rodar(); }
  function esconder() { clearTimeout(N.t); visivel = false; }

  async function escolher(n) {
    if (ui.ocupado || ui.bloqueio || n === S.perfil) return;
    desenho.atual?.piscar();
    const r = await trocarPerfil(n);
    if (r?.ok) mostrar(n, r.mudou);
  }

  onMount(() => {
    const tecla = e => { if (e.key === 'Escape' && visivel) esconder(); };
    addEventListener('keydown', tecla);
    const sair = aoEvento(ev => {
      if (ev.t === 'aviso' && ev.o === 'perfil') { desenho.atual?.piscar(); mostrar(ev.estado.perfil, ev.mudou); }
    });
    return () => { removeEventListener('keydown', tecla); sair(); };
  });
</script>

<div bind:this={caixa} role="group" aria-labelledby="pfTitulo" onpointerenter={pausar} onpointerleave={retomar}
     onfocusin={e => { if (e.target.matches(':focus-visible')) pausar(); }} onfocusout={() => setTimeout(retomar)}>
  <div class="mb-2 flex items-center justify-between px-1">
    <span id="pfTitulo" class="text-[13px] font-semibold">Profile</span>
    <Ack a={ack.perfil} />
  </div>
  <Segmentado opcoes={PERFIS} valor={S.perfil} rotulo="Profile" desligado={ui.ocupado || ui.bloqueio} aoEscolher={escolher} escuro cheio />
  <div class="pf-note mt-2 px-1">
    <p class="apoio text-[13px]" class:off={visivel}>{ui.bloqueio ? 'Can’t change while keys are locked' : 'Key map and Fn layer'}</p>
    <p class="text-[13px] text-slate-50" class:off={!visivel} role="status" aria-live="polite" aria-atomic="true">
      {#if visivel}<span class="sr-only">Profile {perfilMsg}: </span>{msg}{/if}
    </p>
  </div>
  <div class="h-4"></div>
</div>
