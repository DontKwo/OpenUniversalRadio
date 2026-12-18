<script lang="ts">
  import { onDestroy, onMount } from 'svelte';
  import ControlsHubModal from './components/ControlsHubModal.svelte';
  import GodModeDrawer from './components/GodModeDrawer.svelte';
  import PortableBezelFrame from './components/PortableBezelFrame.svelte';
  import QuickTuneModal from './components/QuickTuneModal.svelte';
  import SafetyStrip from './components/SafetyStrip.svelte';
  import SelfTestModal from './components/SelfTestModal.svelte';
  import SvgIcon from './components/SvgIcon.svelte';
  import TopBar from './components/TopBar.svelte';
  import VfoKeypadModal from './components/VfoKeypadModal.svelte';
  import ViewRouter from './components/ViewRouter.svelte';
  import WhyDrawer from './components/WhyDrawer.svelte';
  import { dismissToast, toastQueue } from './lib/errors';
  import { installInputController } from './lib/inputController';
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
  import { UI_STRINGS, TOOLTIPS } from './lib/strings';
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

  const MOBILE_PRIMARY_TABS: NavItem[] = [
    { id: 'home', label: 'Home', testId: 'mobile.nav_home', icon: 'home' },
    { id: 'listen', label: 'Listen', testId: 'mobile.nav_listen', icon: 'radio' },
    { id: 'explore', label: 'Scope', testId: 'mobile.nav_explore', icon: 'spectrum' },
    { id: 'transmit', label: 'TX', testId: 'mobile.nav_transmit', icon: 'transmit' },
  ];

  const MOBILE_EXTRA_VIEWS: NavItem[] = NAV_ITEMS.filter(
    (item) => !MOBILE_PRIMARY_TABS.some((primary) => primary.id === item.id),
  );

  let showMobileMore = false;
  let cleanupInputs: (() => void) | null = null;

  $: visibleNav = NAV_ITEMS.filter(
    (item) => $activeComplexity !== 'beginner' || item.id !== 'engineering',
  );
  $: isExtraViewActive = MOBILE_EXTRA_VIEWS.some((item) => item.id === $activeView);

  function selectMobileView(viewId: ViewId): void {
    activeView.set(viewId);
    window.scrollTo(0, 0);
    showMobileMore = false;
  }

  onMount(() => {
    applyThemeToDocument($activeTheme);
    cleanupInputs = installInputController();
    void refreshAllDaemonData();
    startLiveStream();
  });

  onDestroy(() => {
    cleanupInputs?.();
    cleanupInputs = null;
    stopLiveStream();
  });
</script>

<div class="app-shell">
  <a
    class="skip-link"
    href="#app.main_content"
    data-testid="app.skip_link"
    aria-label="Skip to main content"
  >
    Skip to main content
  </a>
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
        title={TOOLTIPS.retryConnection}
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
          class={toast.severity === 'error' ? 'banner banner-error panel' : 'panel-elevated row-wrap'}
          style="justify-content: space-between;"
          role={toast.severity === 'error' ? 'alert' : 'status'}
          data-testid="toast.item"
          data-item={toast.id}
        >
          <div class="stack" style="gap: 0.15rem;">
            <span>{toast.message}</span>
            {#if toast.detail}
              <span class="muted-text">{toast.detail}</span>
            {/if}
          </div>
          <button
            type="button"
            data-testid="toast.dismiss_btn"
            data-item={toast.id}
            aria-label="Dismiss notification message"
            title={TOOLTIPS.dismissBanner}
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
            aria-current={$activeView === item.id ? 'page' : undefined}
            data-testid="nav.sidebar_item"
            data-item={item.id}
            aria-label={`Open ${item.label} view`}
            title={`Switch to ${item.label}`}
            on:click={() => activeView.set(item.id)}
          >
            <SvgIcon name={item.icon} sizePx={17} />
            {item.label}
          </button>
        {/each}
      </aside>

      <main id="app.main_content" class="main-pane" data-testid="app.main_pane">
        <ViewRouter />
      </main>
    </div>
  {:else if $activeSkin === 'portable'}
    <main id="app.main_content" data-testid="layout.portable">
      <PortableBezelFrame>
        <ViewRouter />
      </PortableBezelFrame>
    </main>
  {:else}
    <div class="mobile-outer" data-testid="layout.mobile">
      <div class="mobile-frame">
        <main id="app.main_content" class="mobile-content">
          <ViewRouter />
        </main>

        {#if showMobileMore}
          <div class="mobile-more-sheet ui-focus-scrim ui-mask-reveal stack" role="dialog" aria-label="More workspaces" data-testid="mobile.more_sheet">
            <div class="row-wrap" style="justify-content: space-between;">
              <strong>More Workspaces</strong>
              <button
                type="button"
                data-testid="mobile.more_close"
                aria-label="Close workspace menu"
                title={TOOLTIPS.closeMenu}
                on:click={() => (showMobileMore = false)}
              >
                Close
              </button>
            </div>
            <div class="grid-panels">
              {#each MOBILE_EXTRA_VIEWS as extra (extra.id)}
                <button
                  type="button"
                  class={$activeView === extra.id ? 'btn-active' : ''}
                  style="justify-content: flex-start;"
                  data-testid="mobile.more_item"
                  data-item={extra.id}
                  aria-label={`Open ${extra.label}`}
                  title={`Open ${extra.label}`}
                  on:click={() => selectMobileView(extra.id)}
                >
                  <SvgIcon name={extra.icon} sizePx={16} />
                  <span>{extra.label}</span>
                </button>
              {/each}
            </div>
          </div>
        {/if}

        <nav class="mobile-bottom-nav" aria-label="Mobile single-handed navigation">
          {#each MOBILE_PRIMARY_TABS as item (item.id)}
            <button
              type="button"
              class={$activeView === item.id ? 'mobile-nav-btn btn-active' : 'mobile-nav-btn'}
              aria-current={$activeView === item.id ? 'page' : undefined}
              data-testid="mobile.nav_item"
              data-item={item.id}
              aria-label={`Open ${item.label}`}
              title={`Open ${item.label}`}
              on:click={() => selectMobileView(item.id)}
            >
              <SvgIcon name={item.icon} sizePx={16} />
              <span>{item.label}</span>
            </button>
          {/each}
          <button
            type="button"
            class={showMobileMore || isExtraViewActive ? 'mobile-nav-btn btn-active' : 'mobile-nav-btn'}
            aria-expanded={showMobileMore}
            data-testid="mobile.nav_more"
            aria-label="Open more radio workspaces menu"
            title={TOOLTIPS.moreWorkspaces}
            on:click={() => (showMobileMore = !showMobileMore)}
          >
            <SvgIcon name="settings" sizePx={16} />
            <span>More</span>
          </button>
        </nav>
      </div>
    </div>
  {/if}

  <SelfTestModal />
  <GodModeDrawer />
  <WhyDrawer />
  <QuickTuneModal />
  <VfoKeypadModal />
  <ControlsHubModal />
</div>
