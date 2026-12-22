import React, { useEffect, useState } from 'react';
import * as stylex from '@stylexjs/stylex';
import { useObservable } from '../lib/observable';
import { activeView, showWhyDrawer, whyDrawerTab } from '../lib/stores';
import { GLOSSARY_ENTRIES, RADIO_TIER_ITEMS, TOOLTIPS, VIEW_TITLES } from '../lib/strings';
import { ourStyles } from '../styles';

export function WhyDrawer(): React.ReactElement | null {
  const open = useObservable(showWhyDrawer);
  const currentView = useObservable(activeView);
  const activeTab = useObservable(whyDrawerTab);
  const [searchTerm, setSearchTerm] = useState<string>('');

  useEffect(() => {
    if (!open) {
      return;
    }
    const onKey = (ev: KeyboardEvent): void => {
      if (ev.key === 'Escape') {
        showWhyDrawer.set(false);
      }
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, [open]);

  if (!open) {
    return null;
  }

  const currentMeta = VIEW_TITLES[currentView];
  const query = searchTerm.trim().toLowerCase();
  const filteredEntries = GLOSSARY_ENTRIES.filter(
    (entry) =>
      !query ||
      entry.term.toLowerCase().includes(query) ||
      entry.summary.toLowerCase().includes(query) ||
      entry.safetyNote.toLowerCase().includes(query),
  );
  const filteredTiers = RADIO_TIER_ITEMS.filter(
    (tier) =>
      !query ||
      tier.name.toLowerCase().includes(query) ||
      tier.summary.toLowerCase().includes(query) ||
      tier.keyParts.toLowerCase().includes(query) ||
      tier.upgradeRole.toLowerCase().includes(query),
  );

  const scrimProps = stylex.props(ourStyles.scrim);
  const modalProps = stylex.props(ourStyles.modalPanel);

  return (
    <div {...scrimProps} className={`ui-focus-scrim ${scrimProps.className ?? ''}`.trim()} role="presentation">
      <div {...modalProps} className={`ui-focus-panel ui-mask-reveal ${modalProps.className ?? ''}`.trim()} role="dialog" aria-modal="true" aria-labelledby="why-title" data-testid="why.drawer">
        <div {...stylex.props(ourStyles.rowBetween)}>
          <h2 id="why-title">Why? Guide &amp; Reference</h2>
          <button
            type="button"
            {...stylex.props(ourStyles.button)}
            data-testid="why.close"
            aria-label="Close Why glossary drawer"
            title={TOOLTIPS.whyClose}
            onClick={() => showWhyDrawer.set(false)}
          >
            Close
          </button>
        </div>

        <div {...stylex.props(ourStyles.rowWrap)} role="tablist" aria-label="Why Drawer Tabs">
          <button
            type="button"
            role="tab"
            aria-selected={activeTab === 'glossary'}
            {...stylex.props(ourStyles.button, activeTab === 'glossary' && ourStyles.buttonActive)}
            data-testid="why.tab_glossary"
            aria-label="Open RF glossary and screen explanation"
            title={TOOLTIPS.whyTabGlossary}
            onClick={() => whyDrawerTab.set('glossary')}
          >
            RF Glossary
          </button>
          <button
            type="button"
            role="tab"
            aria-selected={activeTab === 'tiers'}
            {...stylex.props(ourStyles.button, activeTab === 'tiers' && ourStyles.buttonActive)}
            data-testid="why.tab_tiers"
            aria-label="Open hardware tiers guide"
            title={TOOLTIPS.whyTabTiers}
            onClick={() => whyDrawerTab.set('tiers')}
          >
            Hardware Tiers (K0-K7)
          </button>
        </div>

        {activeTab === 'glossary' ? (
          <input
            type="search"
            value={searchTerm}
            placeholder="Search RF terms..."
            data-testid="why.search"
            aria-label="Search RF glossary"
            title={TOOLTIPS.whySearchGlossary}
            onChange={(ev) => setSearchTerm(ev.target.value)}
          />
        ) : (
          <input
            type="search"
            value={searchTerm}
            placeholder="Search hardware tiers..."
            data-testid="why.tier_search"
            aria-label="Search hardware tiers"
            title={TOOLTIPS.whySearchTiers}
            onChange={(ev) => setSearchTerm(ev.target.value)}
          />
        )}

        {activeTab === 'glossary' ? (
          <div {...stylex.props(ourStyles.stack)} data-testid="why.glossary_list">
            <div {...stylex.props(ourStyles.panelElevated)}>
              <strong>{currentMeta.label}: {currentMeta.subtitle}</strong>
              <p {...stylex.props(ourStyles.muted)}>{currentMeta.why}</p>
            </div>
            {filteredEntries.map((entry) => (
              <div key={entry.id} {...stylex.props(ourStyles.panel)}>
                <strong>{entry.term}</strong>
                <span>{entry.summary}</span>
                <span {...stylex.props(ourStyles.muted)}>{entry.safetyNote}</span>
              </div>
            ))}
          </div>
        ) : (
          <div {...stylex.props(ourStyles.stack)} data-testid="why.tiers_list">
            {filteredTiers.map((tier) => (
              <div key={tier.id} {...stylex.props(ourStyles.panel)} data-testid="why.tier_card" data-item={tier.id}>
                <div {...stylex.props(ourStyles.rowBetween)}>
                  <strong>{tier.name}</strong>
                  <span {...stylex.props(ourStyles.badge)}>{tier.budget}</span>
                </div>
                <span>{tier.summary}</span>
                <span {...stylex.props(ourStyles.muted)}>Parts: {tier.keyParts}</span>
                <span {...stylex.props(ourStyles.muted)}>Upgrade path: {tier.upgradeRole}</span>
              </div>
            ))}
          </div>
        )}
      </div>
    </div>
  );
}
