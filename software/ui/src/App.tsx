import React, { useEffect, useState } from 'react';
import * as stylex from '@stylexjs/stylex';
import { RubberBandScroll } from '@dontkwo/astryx-ui';
import { ControlsHubModal } from './components/ControlsHubModal';
import { GodModeDrawer } from './components/GodModeDrawer';
import { PortableBezelFrame } from './components/PortableBezelFrame';
import { QuickTuneModal } from './components/QuickTuneModal';
import { SafetyStrip } from './components/SafetyStrip';
import { SelfTestModal } from './components/SelfTestModal';
import { SvgIcon, type IconName } from './components/SvgIcon';
import { TopBar } from './components/TopBar';
import { VfoKeypadModal } from './components/VfoKeypadModal';
import { WhyDrawer } from './components/WhyDrawer';
import { dismissToast, installGlobalErrorHandlers, toastQueue } from './lib/errors';
import { installInputController } from './lib/inputController';
import { useObservable } from './lib/observable';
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
import { TOOLTIPS, UI_STRINGS } from './lib/strings';
import { UI_LAYOUT } from './lib/theme';
import type { ViewId } from './lib/types';
import { ourStyles } from './styles';
import { AlertsView } from './views/AlertsView';
import { EngineeringView } from './views/EngineeringView';
import { ExploreView } from './views/ExploreView';
import { HomeView } from './views/HomeView';
import { LearnView } from './views/LearnView';
import { LibraryView } from './views/LibraryView';
import { ListenView } from './views/ListenView';
import { LookUpView } from './views/LookUpView';
import { MapsView } from './views/MapsView';
import { SettingsView } from './views/SettingsView';
import { TransmitView } from './views/TransmitView';

interface NavItem {
  id: ViewId;
  label: string;
  itemKey: string;
  icon: IconName;
}

const NAV_ITEMS: NavItem[] = [
  { id: 'home', label: 'Home', itemKey: 'home', icon: 'home' },
  { id: 'listen', label: 'Listen', itemKey: 'listen', icon: 'radio' },
  { id: 'explore', label: 'Explore', itemKey: 'explore', icon: 'spectrum' },
  { id: 'lookup', label: 'Look Up', itemKey: 'lookup', icon: 'lookup' },
  { id: 'transmit', label: 'Transmit', itemKey: 'transmit', icon: 'transmit' },
  { id: 'library', label: 'Library', itemKey: 'library', icon: 'library' },
  { id: 'maps', label: 'Maps', itemKey: 'maps', icon: 'map' },
  { id: 'engineering', label: 'Engineering', itemKey: 'engineering', icon: 'engineering' },
  { id: 'learn', label: 'Learn', itemKey: 'learn', icon: 'learn' },
  { id: 'alerts', label: 'Alerts', itemKey: 'alerts', icon: 'alerts' },
  { id: 'settings', label: 'Settings', itemKey: 'settings', icon: 'settings' },
];

const MOBILE_PRIMARY_TABS: NavItem[] = [
  { id: 'home', label: 'Home', itemKey: 'home', icon: 'home' },
  { id: 'listen', label: 'Listen', itemKey: 'listen', icon: 'radio' },
  { id: 'explore', label: 'Scope', itemKey: 'explore', icon: 'spectrum' },
  { id: 'transmit', label: 'TX', itemKey: 'transmit', icon: 'transmit' },
];

function renderActiveView(viewId: ViewId): React.ReactElement {
  switch (viewId) {
    case 'home':
      return <HomeView />;
    case 'listen':
      return <ListenView />;
    case 'explore':
      return <ExploreView />;
    case 'lookup':
      return <LookUpView />;
    case 'transmit':
      return <TransmitView />;
    case 'library':
      return <LibraryView />;
    case 'maps':
      return <MapsView />;
    case 'engineering':
      return <EngineeringView />;
    case 'learn':
      return <LearnView />;
    case 'alerts':
      return <AlertsView />;
    case 'settings':
      return <SettingsView />;
  }
}

export function App(): React.ReactElement {
  const skin = useObservable(activeSkin);
  const view = useObservable(activeView);
  const complexity = useObservable(activeComplexity);
  const conn = useObservable(connectionState);
  const offReason = useObservable(offlineReason);
  const toasts = useObservable(toastQueue);
  const [showMobileMore, setShowMobileMore] = useState<boolean>(false);
  const [showTopDrawer, setShowTopDrawer] = useState<boolean>(false);

  useEffect(() => {
    installGlobalErrorHandlers();
    applyThemeToDocument(activeTheme.get());
    const cleanup = installInputController();
    void refreshAllDaemonData();
    startLiveStream();
    return () => {
      cleanup();
      stopLiveStream();
    };
  }, []);

  const visibleNav = NAV_ITEMS.filter((item) => complexity !== 'beginner' || item.id !== 'engineering');
  const mobileExtra = visibleNav.filter((item) => !MOBILE_PRIMARY_TABS.some((p) => p.id === item.id));
  const mobileNavProps = stylex.props(ourStyles.mobileBottomNav);
  const scrimProps = stylex.props(ourStyles.scrim);
  const modalProps = stylex.props(ourStyles.modalPanel);

  const selectMobileView = (viewId: ViewId): void => {
    activeView.set(viewId);
    if (typeof window !== 'undefined') {
      window.scrollTo(0, 0);
    }
    setShowMobileMore(false);
    setShowTopDrawer(false);
  };

  return (
    <div {...stylex.props(ourStyles.shellRoot)}>
      <a
        href="#app-main-content"
        {...stylex.props(ourStyles.skipLink)}
        data-testid="app.skip_link"
        onClick={(ev) => {
          ev.preventDefault();
          const target = document.getElementById('app-main-content');
          target?.focus();
        }}
      >
        Skip to main radio workspace
      </a>

      <SafetyStrip />
      <TopBar mobileMenuOpen={showTopDrawer} onToggleMobileMenu={() => setShowTopDrawer((p) => !p)} />

      {skin === 'mobile' && showTopDrawer ? (
        <nav {...stylex.props(ourStyles.panelElevated, ourStyles.rowWrap)} aria-label="Quick Workspace Menu" data-testid="topbar.mobile_drawer">
          {visibleNav.map((item) => (
            <button
              key={item.id}
              type="button"
              {...stylex.props(ourStyles.button, view === item.id && ourStyles.buttonActive)}
              data-testid="topbar.mobile_item"
              data-item={item.itemKey}
              aria-label={item.label}
              title={item.label}
              onClick={() => selectMobileView(item.id)}
            >
              <SvgIcon name={item.icon} size={18} />
              <span>{item.label}</span>
            </button>
          ))}
        </nav>
      ) : null}

      {conn === 'offline' ? (
        <div {...stylex.props(ourStyles.panelElevated, ourStyles.rowBetween)} role="status" data-testid="app.offline_banner">
          <span>
            <strong>{UI_STRINGS.daemonOfflineTitle}:</strong> {offReason || UI_STRINGS.daemonOfflineDetail}
          </span>
          <button
            type="button"
            {...stylex.props(ourStyles.button, ourStyles.buttonPrimary)}
            data-testid="app.retry_connect"
            aria-label="Retry daemon connection"
            title={TOOLTIPS.retryConnection}
            onClick={() => {
              void refreshAllDaemonData();
              startLiveStream();
            }}
          >
            {UI_STRINGS.retryConnection}
          </button>
        </div>
      ) : null}

      {toasts.length > 0 ? (
        <div
          {...stylex.props(ourStyles.stack)}
          style={{
            position: 'fixed',
            right: UI_LAYOUT.toastRight,
            ...(skin === 'desktop'
              ? { top: UI_LAYOUT.toastTopDesktop }
              : { bottom: skin === 'mobile' ? UI_LAYOUT.toastBottomMobile : UI_LAYOUT.toastBottomDesktop }),
            zIndex: 90,
            maxWidth: UI_LAYOUT.toastMaxW,
            pointerEvents: 'none',
          }}
        >
          {toasts.map((t) => (
            <div key={t.id} {...stylex.props(ourStyles.panelElevated, ourStyles.rowBetween)} style={{ pointerEvents: 'none' }} role="status" data-testid="toast.item">
              <span>{t.message}</span>
              <button type="button" {...stylex.props(ourStyles.button)} style={{ pointerEvents: 'auto' }} data-testid="toast.dismiss_btn" aria-label="Dismiss message" title={TOOLTIPS.dismissBanner} onClick={() => dismissToast(t.id)}>Dismiss</button>
            </div>
          ))}
        </div>
      ) : null}

      {skin === 'portable' ? (
        <main id="app-main-content" tabIndex={-1} data-testid="layout.portable">
          <PortableBezelFrame />
        </main>
      ) : skin === 'mobile' ? (
        <div data-testid="layout.mobile" style={{ display: 'flex', flexDirection: 'column', minHeight: 0, flex: '1 1 auto' }}>
          <RubberBandScroll>
            <main id="app-main-content" tabIndex={-1} {...stylex.props(ourStyles.mainPane)} data-testid="app.main_pane">
              {renderActiveView(view)}
            </main>
          </RubberBandScroll>

          <nav
            {...mobileNavProps}
            className={`mobile-bottom-nav ${mobileNavProps.className ?? ''}`.trim()}
            aria-label="Mobile Navigation"
            data-testid="mobile.bottom_nav"
          >
            {MOBILE_PRIMARY_TABS.map((tab) => (
              <button
                key={tab.id}
                type="button"
                {...stylex.props(ourStyles.button, view === tab.id && ourStyles.buttonActive)}
                data-testid="mobile.nav_item"
                data-item={tab.itemKey}
                aria-label={tab.label}
                title={tab.label}
                onClick={() => selectMobileView(tab.id)}
              >
                <SvgIcon name={tab.icon} size={18} />
                <span>{tab.label}</span>
              </button>
            ))}
            <button
              type="button"
              {...stylex.props(ourStyles.button, showMobileMore && ourStyles.buttonActive)}
              data-testid="mobile.nav_more"
              aria-label="Open more radio workspaces"
              title={TOOLTIPS.mobileNavMore}
              onClick={() => setShowMobileMore((prev) => !prev)}
            >
              More
            </button>
          </nav>

          {showMobileMore ? (
            <div {...scrimProps} className={`ui-focus-scrim ${scrimProps.className ?? ''}`.trim()} role="presentation">
              <div {...modalProps} className={`ui-focus-panel ui-mask-reveal ${modalProps.className ?? ''}`.trim()} role="dialog" aria-modal="true" aria-label="More workspaces" data-testid="mobile.more_sheet">
                <div {...stylex.props(ourStyles.rowBetween)}>
                  <strong>Workspaces &amp; Tools</strong>
                  <button type="button" {...stylex.props(ourStyles.button)} data-testid="mobile.more_close" aria-label="Close more sheet" title={TOOLTIPS.mobileMoreClose} onClick={() => setShowMobileMore(false)}>Close</button>
                </div>
                <div {...stylex.props(ourStyles.gridCards)}>
                  {mobileExtra.map((item) => (
                    <button
                      key={item.id}
                      type="button"
                      {...stylex.props(ourStyles.button, view === item.id && ourStyles.buttonActive)}
                      data-testid="mobile.more_item"
                      data-item={item.itemKey}
                      aria-label={item.label}
                      title={item.label}
                      onClick={() => selectMobileView(item.id)}
                    >
                      <SvgIcon name={item.icon} size={18} />
                      <span>{item.label}</span>
                    </button>
                  ))}
                </div>
              </div>
            </div>
          ) : null}
        </div>
      ) : (
        <div {...stylex.props(ourStyles.desktopBody)} data-testid="layout.desktop">
          <aside {...stylex.props(ourStyles.sidebar)} aria-label="Primary Workspaces">
            {visibleNav.map((item) => (
              <button
                key={item.id}
                type="button"
                {...stylex.props(ourStyles.button, view === item.id && ourStyles.buttonActive)}
                style={{ justifyContent: 'flex-start' }}
                data-testid="nav.sidebar_item"
                data-item={item.itemKey}
                aria-label={item.label}
                title={item.label}
                onClick={() => activeView.set(item.id)}
              >
                <SvgIcon name={item.icon} size={18} />
                <span>{item.label}</span>
              </button>
            ))}
          </aside>

          <RubberBandScroll>
            <main id="app-main-content" tabIndex={-1} {...stylex.props(ourStyles.mainPane)} data-testid="app.main_pane">
              {renderActiveView(view)}
            </main>
          </RubberBandScroll>
        </div>
      )}

      <SelfTestModal />
      <GodModeDrawer />
      <WhyDrawer />
      <QuickTuneModal />
      <VfoKeypadModal />
      <ControlsHubModal />
    </div>
  );
}
