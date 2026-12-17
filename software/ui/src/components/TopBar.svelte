<script lang="ts">
  import {
    activeComplexity,
    activeSkin,
    activeView,
    setUserComplexity,
    showControlsModal,
    showGodModeDrawer,
    showQuickPalette,
    showSelfTestModal,
    showWhyDrawer,
    whyDrawerTab,
  } from '../lib/stores';
  import { TOOLTIPS } from '../lib/strings';
  import type { ComplexityLevel, DeviceSkin } from '../lib/types';
  import SvgIcon from './SvgIcon.svelte';

  let mobileMenuOpen = false;

  function setSkin(nextSkin: DeviceSkin): void {
    activeSkin.set(nextSkin);
  }

  function handleComplexityChange(event: Event): void {
    const selectEl = event.currentTarget as HTMLSelectElement;
    setUserComplexity(selectEl.value as ComplexityLevel);
  }
</script>

<nav class="topbar" aria-label="Workspace utilities and skin switcher">
  <div class="topbar-cluster topbar-primary">
    <button
      type="button"
      class={$activeView === 'home' ? 'btn-active' : ''}
      data-testid="nav.home"
      aria-label="Go to home tiles screen"
      title={TOOLTIPS.openHomeTiles}
      on:click={() => activeView.set('home')}
    >
      <SvgIcon name="home" sizePx={16} />
      Home
    </button>

    <button
      type="button"
      class={$activeSkin === 'portable' ? 'btn-active' : ''}
      data-testid="skin.portable"
      aria-label="Switch to Portable 800x480 hardware bezel skin"
      title={TOOLTIPS.skinPortable}
      on:click={() => setSkin('portable')}
    >
      Portable Bezel
    </button>

    <button
      type="button"
      class={$activeSkin === 'mobile' ? 'btn-active' : ''}
      data-testid="skin.mobile"
      aria-label="Switch to Mobile compact single-handed layout skin"
      title={TOOLTIPS.skinMobile}
      on:click={() => setSkin('mobile')}
    >
      Mobile
    </button>

    <button
      type="button"
      class="btn-primary"
      data-testid="topbar.selftest"
      aria-label="Run one-tap system self-test"
      title={TOOLTIPS.runSelfTest}
      on:click={() => showSelfTestModal.set(true)}
    >
      <SvgIcon name="test" sizePx={16} />
      Self-Test
    </button>

    <button
      type="button"
      class="topbar-menu-toggle"
      aria-expanded={mobileMenuOpen}
      data-testid="topbar.menu_toggle"
      aria-label="Toggle workspace tools and mode controls"
      title="Expand or collapse extra workspace tool buttons"
      on:click={() => (mobileMenuOpen = !mobileMenuOpen)}
    >
      {mobileMenuOpen ? 'Hide Tools' : 'Tools'}
    </button>
  </div>

  <div class={mobileMenuOpen ? 'topbar-cluster topbar-collapsible' : 'topbar-cluster topbar-collapsible topbar-collapsed'}>
    <button
      type="button"
      class={$activeSkin === 'desktop' ? 'btn-active' : ''}
      data-testid="skin.desktop"
      aria-label="Switch to Desktop full layout skin"
      title={TOOLTIPS.skinDesktop}
      on:click={() => setSkin('desktop')}
    >
      Desktop
    </button>

    <label class="field-label" for="topbar.complexity">Mode:</label>
    <select
      id="topbar.complexity"
      data-testid="topbar.complexity"
      aria-label="Adaptive interface complexity level"
      title={TOOLTIPS.complexitySelect}
      value={$activeComplexity}
      on:change={handleComplexityChange}
    >
      <option value="beginner">Beginner</option>
      <option value="intermediate">Intermediate</option>
      <option value="expert">Expert</option>
    </select>

    <button
      type="button"
      data-testid="topbar.godmode"
      aria-label="Open OUR-Sim God-Mode Simulator panel"
      title={TOOLTIPS.openGodMode}
      on:click={() => showGodModeDrawer.set(true)}
    >
      <SvgIcon name="wrench" sizePx={16} />
      God-Mode Sim
    </button>

    <button
      type="button"
      data-testid="topbar.why"
      aria-label="Open Why guide and RF glossary"
      title={TOOLTIPS.openWhy}
      on:click={() => {
        whyDrawerTab.set('glossary');
        showWhyDrawer.set(true);
      }}
    >
      <SvgIcon name="help" sizePx={16} />
      Why?
    </button>

    <button
      type="button"
      data-testid="topbar.quick_tune"
      aria-label="Open Quick Tune frequency and command palette"
      title={TOOLTIPS.openQuickTune}
      on:click={() => showQuickPalette.set(true)}
    >
      <SvgIcon name="lookup" sizePx={16} />
      Quick Tune
    </button>

    <button
      type="button"
      data-testid="topbar.controls"
      aria-label="Open controller shortcuts, gamepads, and tablet setup"
      title={TOOLTIPS.openControls}
      on:click={() => showControlsModal.set(true)}
    >
      Controls
    </button>
  </div>
</nav>
