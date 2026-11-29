<script lang="ts">
  import { onDestroy, onMount } from 'svelte';
  import GodModeDrawer from './components/GodModeDrawer.svelte';
  import PortableBezelFrame from './components/PortableBezelFrame.svelte';
  import SafetyStrip from './components/SafetyStrip.svelte';
  import SelfTestModal from './components/SelfTestModal.svelte';
  import SvgIcon from './components/SvgIcon.svelte';
  import TopBar from './components/TopBar.svelte';
  import ViewRouter from './components/ViewRouter.svelte';
  import WhyDrawer from './components/WhyDrawer.svelte';
  import { dismissToast, toastQueue } from './lib/errors';
  import {
    activeComplexity,
    activeSkin,
    activeTheme,
    activeView,
    applyThemeToDocument,
    connectionState,
    offlineReason,
    refreshAllDaemonData,
    startLiveStream,
    stopLiveStream,
  } from './lib/stores';
  import { UI_STRINGS } from './lib/strings';
  import type { ViewId } from './lib/types';

  interface NavItem {
    id: ViewId;
    label: string;
    testId: string;
    icon:
      | 'home'
      | 'radio'
      | 'spectrum'
      | 'lookup'
      | 'transmit'
      | 'library'
      | 'map'
      | 'engineering'
      | 'learn'
      | 'alerts'
      | 'settings';
  }

  const NAV_ITEMS: NavItem[] = [
    { id: 'home', label: 'Home', testId: 'nav.sidebar_home', icon: 'home' },
    { id: 'listen', label: 'Listen', testId: 'nav.listen', icon: 'radio' },
    { id: 'explore', label: 'Explore', testId: 'nav.explore', icon: 'spectrum' },
    { id: 'lookup', label: 'Look Up', testId: 'nav.lookup', icon: 'lookup' },
    { id: 'transmit', label: 'Transmit', testId: 'nav.transmit', icon: 'transmit' },
    { id: 'library', label: 'Library', testId: 'nav.library', icon: 'library' },
    { id: 'maps', label: 'Maps', testId: 'nav.maps', icon: 'map' },
    { id: 'engineering', label: 'Engineering', testId: 'nav.engineering', icon: 'engineering' },
    { id: 'learn', label: 'Learn', testId: 'nav.learn', icon: 'learn' },
    { id: 'alerts', label: 'Alerts', testId: 'nav.alerts', icon: 'alerts' },
    { id: 'settings', label: 'Settings', testId: 'nav.settings', icon: 'settings' },
  ];

  const MOBILE_NAV_ITEMS: NavItem[] = [
    { id: 'home', label: 'Home', testId: 'mobile.nav_home', icon: 'home' },
    { id: 'listen', label: 'Listen', testId: 'mobile.nav_listen', icon: 'radio' },
    { id: 'explore', label: 'Scope', testId: 'mobile.nav_explore', icon: 'spectrum' },
    { id: 'transmit', label: 'TX', testId: 'mobile.nav_transmit', icon: 'transmit' },
    { id: 'settings', label: 'More', testId: 'mobile.nav_settings', icon: 'settings' },
  ];

  $: visibleNav = NAV_ITEMS.filter(
    (item) => $activeComplexity !== 'beginner' || item.id !== 'engineering',
  );

  onMount(() => {
    applyThemeToDocument($activeTheme);
    void refreshAllDaemonData();
    startLiveStream();
  });

  onDestroy(() => {
    stopLiveStream();
  });
</script>

<div class="app-shell">
  <SafetyStrip />
  <TopBar />

  {#if $connectionState === 'offline'}
    <div class="banner banner-offline" role="status" data-testid="app.offline_banner">
      <div>
        <strong>{UI_STRINGS.daemonOfflineTitle}:</strong>
        <span>{$offlineReason || UI_STRINGS.daemonOfflineDetail}</span>
      </div>
      <button
        type="button"
        class="btn-primary"
        data-testid="app.retry_connect"
        aria-label="Retry connection to radio daemon"
        title="Retry Connection"
        on:click={() => {
          void refreshAllDaemonData();
          startLiveStream();
        }}
      >
        {UI_STRINGS.retryConnection}
      </button>
    </div>
  {/if}

  {#if $toastQueue.length > 0}
    <div class="stack" style="padding: 0.45rem 0.9rem 0;" aria-live="polite">
      {#each $toastQueue as toast (toast.id)}
        <div
          class={toast.severity === 'error' ? 'banner banner-error card' : 'card-elevated row-wrap'}
          style="justify-content: space-between;"
          role={toast.severity === 'error' ? 'alert' : 'status'}
          data-testid={`toast.${toast.id}`}
        >
          <span>{toast.message}</span>
          <button
            type="button"
            data-testid={`toast.dismiss_${toast.id}`}
            aria-label="Dismiss notification message"
            title="Dismiss Message"
            on:click={() => dismissToast(toast.id)}
          >
            {UI_STRINGS.dismissBanner}
          </button>
        </div>
      {/each}
    </div>
  {/if}

  {#if $activeSkin === 'desktop'}
    <div class="desktop-workspace" data-testid="layout.desktop">
      <aside class="sidebar-nav" aria-label="Primary workspace navigation">
        {#each visibleNav as item (item.id)}
          <button
            type="button"
            class={$activeView === item.id ? 'nav-item btn-active' : 'nav-item'}
            data-testid={item.testId}
            aria-label={`Open ${item.label} view`}
            title={`Switch to ${item.label}`}
            on:click={() => activeView.set(item.id)}
          >
            <SvgIcon name={item.icon} sizePx={17} />
            {item.label}
          </button>
        {/each}
      </aside>

      <main class="main-pane" data-testid="app.main_pane">
        <ViewRouter />
      </main>
    </div>
  {:else if $activeSkin === 'portable'}
    <main data-testid="layout.portable">
      <PortableBezelFrame>
        <ViewRouter />
      </PortableBezelFrame>
    </main>
  {:else}
    <div class="mobile-outer" data-testid="layout.mobile">
      <div class="mobile-frame">
        <main class="mobile-content">
          <ViewRouter />
        </main>

        <nav class="mobile-bottom-nav" aria-label="Mobile single-handed navigation">
          {#each MOBILE_NAV_ITEMS as item (item.id)}
            <button
              type="button"
              class={$activeView === item.id ? 'mobile-nav-btn btn-active' : 'mobile-nav-btn'}
              data-testid={item.testId}
              aria-label={`Open ${item.label}`}
              title={`Open ${item.label}`}
              on:click={() => activeView.set(item.id)}
            >
              <SvgIcon name={item.icon} sizePx={16} />
              <span>{item.label}</span>
            </button>
          {/each}
        </nav>
      </div>
    </div>
  {/if}

  <SelfTestModal />
  <GodModeDrawer />
  <WhyDrawer />
</div>
