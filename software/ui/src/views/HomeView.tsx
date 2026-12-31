import React, { useState } from 'react';
import * as stylex from '@stylexjs/stylex';
import { apiClient } from '../lib/api';
import { pushToast, toFriendlyError } from '../lib/errors';
import { useObservable } from '../lib/observable';
import {
  activeComplexity,
  activeView,
  daemonStatus,
  refreshAllDaemonData,
  showWhyDrawer,
  taskList,
  whyDrawerTab,
} from '../lib/stores';
import { formatFrequencyHz, TOOLTIPS } from '../lib/strings';
import type { TaskRecipe, ViewId } from '../lib/types';
import { ourStyles } from '../styles';
import { SvgIcon, type IconName } from '../components/SvgIcon';

interface HomeTile {
  id: ViewId;
  itemKey: string;
  title: string;
  summary: string;
  expertOnly?: boolean;
  icon: IconName;
}

const HOME_TILES: HomeTile[] = [
  { id: 'listen', itemKey: 'listen', title: 'Listen', summary: 'One-tap goals, antenna checks, and audio monitor', icon: 'radio' },
  { id: 'explore', itemKey: 'explore', title: 'Explore', summary: 'Live spectrum scope, waterfall, and 30s IQ rewind', icon: 'spectrum' },
  { id: 'lookup', itemKey: 'lookup', title: 'Look Up', summary: 'Simulated ADS-B, AIS, NOAA, and APRS events', icon: 'lookup' },
  { id: 'transmit', itemKey: 'transmit', title: 'Transmit', summary: 'Hard Floor guard, drive ladder, safety interlock, PTT', icon: 'transmit' },
  { id: 'library', itemKey: 'library', title: 'Library', summary: 'SigMF IQ captures, metadata viewer, and exports', icon: 'library' },
  { id: 'maps', itemKey: 'maps', title: 'Maps', summary: 'Offline range radar plotting aircraft, ships, and packets', icon: 'map' },
  { id: 'engineering', itemKey: 'engineering', title: 'Engineering', summary: 'OET-65 exposure, link budget, DC drop, digital twin', expertOnly: true, icon: 'engineering' },
  { id: 'learn', itemKey: 'learn', title: 'Learn', summary: 'Guided OUR-Sim labs and interactive RF knowledge quiz', icon: 'learn' },
  { id: 'alerts', itemKey: 'alerts', title: 'Alerts', summary: 'Occupancy watch rules and threshold trigger history', icon: 'alerts' },
  { id: 'settings', itemKey: 'settings', title: 'Settings', summary: 'Themes, YAML config, HAL hardware link, Firmware Dry-Run', icon: 'settings' },
];

export function HomeView(): React.ReactElement {
  const status = useObservable(daemonStatus);
  const complexity = useObservable(activeComplexity);
  const tasks = useObservable(taskList);
  const [busyTaskId, setBusyTaskId] = useState<string>('');

  const tiles = HOME_TILES.filter((tile) => complexity !== 'beginner' || !tile.expertOnly);
  const recommendedTasks = tasks.slice(0, 4);

  const activateQuickTask = async (task: TaskRecipe): Promise<void> => {
    setBusyTaskId(task.id);
    try {
      await apiClient.activateTask(task.id);
      await refreshAllDaemonData();
      pushToast('info', `Activated ${task.title} (${formatFrequencyHz(task.center_hz)})`);
      activeView.set('explore');
    } catch (err: unknown) {
      pushToast('error', toFriendlyError(err));
    } finally {
      setBusyTaskId('');
    }
  };

  return (
    <section {...stylex.props(ourStyles.stack)} aria-label="Home Dashboard">
      <div {...stylex.props(ourStyles.panel, ourStyles.rowBetween)}>
        <div {...stylex.props(ourStyles.stack)}>
          <h1>Open Universal Radio</h1>
          <span {...stylex.props(ourStyles.muted)}>
            Tuned to {formatFrequencyHz(status.center_hz)} ({status.mode}) via{' '}
            {status.sim_active ? 'OUR-Sim Engine' : status.hal_backend ?? 'Hardware'}
          </span>
        </div>
        <div {...stylex.props(ourStyles.rowWrap)}>
          <button
            type="button"
            {...stylex.props(ourStyles.button, ourStyles.buttonPrimary)}
            data-testid="home.quick_explore"
            aria-label="Open live spectrum waterfall workspace"
            title={TOOLTIPS.homeQuickExplore}
            onClick={() => activeView.set('explore')}
          >
            Open Spectrum Scope
          </button>
          <button
            type="button"
            {...stylex.props(ourStyles.button)}
            data-testid="home.view_tiers_guide"
            aria-label="Open radio hardware tiers guide"
            title={TOOLTIPS.homeViewTiers}
            onClick={() => {
              whyDrawerTab.set('tiers');
              showWhyDrawer.set(true);
            }}
          >
            Hardware Tiers
          </button>
          <button
            type="button"
            {...stylex.props(ourStyles.button)}
            data-testid="home.learn_quick_build"
            aria-label="Open guided RF simulator labs"
            title={TOOLTIPS.homeLearnBuild}
            onClick={() => activeView.set('learn')}
          >
            Learn &amp; Labs
          </button>
        </div>
      </div>

      <div {...stylex.props(ourStyles.gridCards)}>
        {tiles.map((tile) => (
          <button
            key={tile.id}
            type="button"
            {...stylex.props(ourStyles.panel, ourStyles.stack)}
            style={{ textAlign: 'left', cursor: 'pointer' }}
            data-testid="home.tile_btn"
            data-item={tile.itemKey}
            aria-label={`Open ${tile.title} workspace`}
            title={`Open ${tile.title}`}
            onClick={() => activeView.set(tile.id)}
          >
            <div {...stylex.props(ourStyles.rowWrap)}>
              <SvgIcon name={tile.icon} size={20} />
              <strong>{tile.title}</strong>
            </div>
            <span {...stylex.props(ourStyles.muted)}>{tile.summary}</span>
          </button>
        ))}
      </div>

      {recommendedTasks.length > 0 ? (
        <div {...stylex.props(ourStyles.panel)}>
          <div {...stylex.props(ourStyles.rowBetween)}>
            <strong>Quick Listening Tasks</strong>
            <button
              type="button"
              {...stylex.props(ourStyles.button)}
              data-testid="home.see_all_tasks"
              aria-label="View all listening task recipes"
              title={TOOLTIPS.homeSeeAllTasks}
              onClick={() => activeView.set('listen')}
            >
              All Tasks
            </button>
          </div>
          <div {...stylex.props(ourStyles.rowWrap)}>
            {recommendedTasks.map((task) => (
              <button
                key={task.id}
                type="button"
                {...stylex.props(ourStyles.button)}
                disabled={busyTaskId === task.id}
                data-testid="home.launch_task"
                data-item={task.id}
                aria-label={`Tune ${task.title}`}
                title={task.summary}
                onClick={() => void activateQuickTask(task)}
              >
                {task.title} ({formatFrequencyHz(task.center_hz)})
              </button>
            ))}
          </div>
        </div>
      ) : null}
    </section>
  );
}
