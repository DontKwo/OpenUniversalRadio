import React from 'react';
import * as stylex from '@stylexjs/stylex';
import { MoreOptionsMenu, ThemeToggle } from '@dontkwo/astryx-ui';
import { useObservable } from '../lib/observable';
import {
  activeComplexity,
  activeSkin,
  activeTheme,
  activeView,
  applyThemeToDocument,
  setUserComplexity,
  showControlsModal,
  showGodModeDrawer,
  showQuickPalette,
  showSelfTestModal,
  showWhyDrawer,
} from '../lib/stores';
import { TOOLTIPS } from '../lib/strings';
import type { ComplexityLevel } from '../lib/types';
import { ourStyles } from '../styles';

export function TopBar({
  mobileMenuOpen,
  onToggleMobileMenu,
}: {
  mobileMenuOpen: boolean;
  onToggleMobileMenu: () => void;
}): React.ReactElement {
  const skin = useObservable(activeSkin);
  const complexity = useObservable(activeComplexity);
  const theme = useObservable(activeTheme);
  const isMobile = skin === 'mobile';

  return (
    <div {...stylex.props(ourStyles.topBar)} data-testid="topbar.bar">
      <div {...stylex.props(ourStyles.rowWrap)}>
        {isMobile ? (
          <button
            type="button"
            {...stylex.props(ourStyles.button)}
            data-testid="topbar.menu_toggle"
            aria-label="Toggle workspace menu"
            aria-expanded={mobileMenuOpen}
            title={TOOLTIPS.closeMenu}
            onClick={onToggleMobileMenu}
          >
            {mobileMenuOpen ? 'Close' : 'Menu'}
          </button>
        ) : null}

        <button
          type="button"
          {...stylex.props(ourStyles.button)}
          data-testid="topbar.home"
          aria-label="Return to Home dashboard"
          title={TOOLTIPS.openHomeTiles}
          onClick={() => activeView.set('home')}
        >
          Home
        </button>

        <button
          type="button"
          {...stylex.props(ourStyles.button)}
          data-testid="topbar.quick_tune"
          aria-label="Open Quick Tune and Command Palette"
          title={TOOLTIPS.openQuickTune}
          onClick={() => showQuickPalette.set(true)}
        >
          Quick Tune
        </button>

        <button
          type="button"
          {...stylex.props(ourStyles.button)}
          data-testid="topbar.selftest"
          aria-label="Run one-tap system self-test"
          title={TOOLTIPS.runSelfTest}
          onClick={() => showSelfTestModal.set(true)}
        >
          Self-Test
        </button>

        <label {...stylex.props(ourStyles.fieldLabel)} htmlFor="topbar.complexity">
          Depth
        </label>
        <select
          id="topbar.complexity"
          value={complexity}
          data-testid="topbar.complexity"
          aria-label="Interface complexity level"
          title={TOOLTIPS.complexitySelect}
          onChange={(ev) => setUserComplexity(ev.target.value as ComplexityLevel)}
        >
          <option value="beginner">Beginner</option>
          <option value="intermediate">Intermediate</option>
          <option value="expert">Expert</option>
        </select>

        <ThemeToggle
          theme={theme === 'modern-light' ? 'light' : 'dark'}
          onToggle={() =>
            applyThemeToDocument(theme === 'modern-light' ? 'modern-dark' : 'modern-light')
          }
        />
      </div>

      <MoreOptionsMenu label="More options">
        <div {...stylex.props(ourStyles.rowWrap)} data-testid="topbar.more_options">
          <button
            type="button"
            {...stylex.props(ourStyles.button, skin === 'desktop' && ourStyles.buttonActive)}
            data-testid="skin.desktop"
            aria-label="Desktop workspace layout"
            title={TOOLTIPS.skinDesktop}
            onClick={() => activeSkin.set('desktop')}
          >
            Desktop
          </button>
          <button
            type="button"
            {...stylex.props(ourStyles.button, skin === 'portable' && ourStyles.buttonActive)}
            data-testid="skin.portable"
            aria-label="Portable Bezel 800x480 layout"
            title={TOOLTIPS.skinPortable}
            onClick={() => activeSkin.set('portable')}
          >
            Portable Bezel
          </button>
          <button
            type="button"
            {...stylex.props(ourStyles.button, skin === 'mobile' && ourStyles.buttonActive)}
            data-testid="skin.mobile"
            aria-label="Mobile compact layout"
            title={TOOLTIPS.skinMobile}
            onClick={() => activeSkin.set('mobile')}
          >
            Mobile
          </button>
          <button
            type="button"
            {...stylex.props(ourStyles.button)}
            data-testid="topbar.godmode"
            aria-label="Open Simulator Fault and Antenna Drawer"
            title={TOOLTIPS.openGodMode}
            onClick={() => showGodModeDrawer.set(true)}
          >
            Simulator Drawer
          </button>
          <button
            type="button"
            {...stylex.props(ourStyles.button)}
            data-testid="topbar.why"
            aria-label="Open RF Reference and Glossary"
            title={TOOLTIPS.openWhy}
            onClick={() => showWhyDrawer.set(true)}
          >
            Glossary
          </button>
          <button
            type="button"
            {...stylex.props(ourStyles.button)}
            data-testid="topbar.controls"
            aria-label="Open Controllers and Companion Hub"
            title={TOOLTIPS.openControls}
            onClick={() => showControlsModal.set(true)}
          >
            Controls
          </button>
        </div>
      </MoreOptionsMenu>
    </div>
  );
}
