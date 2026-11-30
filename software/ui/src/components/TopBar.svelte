<script lang="ts">
  import {
    activeComplexity,
    activeSkin,
    activeView,
    setUserComplexity,
    showGodModeDrawer,
    showSelfTestModal,
    showWhyDrawer,
    whyDrawerTab,
  } from '../lib/stores';
  import type { ComplexityLevel, DeviceSkin } from '../lib/types';
  import SvgIcon from './SvgIcon.svelte';

  function setSkin(nextSkin: DeviceSkin): void {
    activeSkin.set(nextSkin);
  }

  function handleComplexityChange(event: Event): void {
    const selectEl = event.currentTarget as HTMLSelectElement;
    setUserComplexity(selectEl.value as ComplexityLevel);
  }
</script>

<nav class="topbar" aria-label="Workspace utilities and skin switcher">
  <div class="topbar-cluster">
    <button
      type="button"
      class={$activeView === 'home' ? 'btn-active' : ''}
      data-testid="nav.home"
      aria-label="Go to home tiles screen"
      title="Open Home Tiles Dashboard"
      on:click={() => activeView.set('home')}
    >
      <SvgIcon name="home" sizePx={16} />
      Home
    </button>

    <button
      type="button"
      class={$activeSkin === 'desktop' ? 'btn-active' : ''}
      data-testid="skin.desktop"
      aria-label="Switch to Desktop full layout skin"
      title="Desktop Dual-Pane Layout"
      on:click={() => setSkin('desktop')}
    >
      Desktop
    </button>

    <button
      type="button"
      class={$activeSkin === 'portable' ? 'btn-active' : ''}
      data-testid="skin.portable"
      aria-label="Switch to Portable 800x480 hardware bezel skin"
      title="Portable Bezel 800x480 Hardware Shell"
      on:click={() => setSkin('portable')}
    >
      Portable Bezel
    </button>

    <button
      type="button"
      class={$activeSkin === 'mobile' ? 'btn-active' : ''}
      data-testid="skin.mobile"
      aria-label="Switch to Mobile 360px single-handed layout skin"
      title="Mobile 360px Single-Handed Layout"
      on:click={() => setSkin('mobile')}
    >
      Mobile 360px
    </button>
  </div>

  <div class="topbar-cluster">
    <label class="field-label" for="complexity-select">Mode:</label>
    <select
      id="complexity-select"
      data-testid="topbar.complexity"
      aria-label="Adaptive interface complexity level"
      title="Select Beginner, Intermediate, or Expert interface depth"
      value={$activeComplexity}
      on:change={handleComplexityChange}
    >
      <option value="beginner">Beginner</option>
      <option value="intermediate">Intermediate</option>
      <option value="expert">Expert</option>
    </select>

    <button
      type="button"
      class="btn-primary"
      data-testid="topbar.selftest"
      aria-label="Run one-tap system self-test"
      title="Open One-Tap Self-Test Diagnostics"
      on:click={() => showSelfTestModal.set(true)}
    >
      <SvgIcon name="test" sizePx={16} />
      Self-Test
    </button>

    <button
      type="button"
      data-testid="topbar.godmode"
      aria-label="Open OUR-Sim God-Mode Simulator panel"
      title="Open Simulator Fault and Antenna Drawer"
      on:click={() => showGodModeDrawer.set(true)}
    >
      <SvgIcon name="wrench" sizePx={16} />
      God-Mode Sim
    </button>

    <button
      type="button"
      data-testid="topbar.why"
      aria-label="Open Why guide and RF glossary"
      title="Explain Current Screen and RF Glossary"
      on:click={() => {
        whyDrawerTab.set('glossary');
        showWhyDrawer.set(true);
      }}
    >
      <SvgIcon name="help" sizePx={16} />
      Why?
    </button>
  </div>
</nav>
