import React, { useState } from 'react';
import * as stylex from '@stylexjs/stylex';
import { apiClient } from '../lib/api';
import { pushToast, toFriendlyError } from '../lib/errors';
import { useObservable } from '../lib/observable';
import {
  audioEnabled,
  audioVolume,
  daemonStatus,
  refreshAllDaemonData,
  squelchDb,
  taskList,
  toggleAudioMonitor,
  updateAudioVolume,
  updateSquelch,
} from '../lib/stores';
import { formatFrequencyHz, TOOLTIPS } from '../lib/strings';
import type { TaskRecipe } from '../lib/types';
import { ourStyles } from '../styles';

export function ListenView(): React.ReactElement {
  const status = useObservable(daemonStatus);
  const tasks = useObservable(taskList);
  const isAudioOn = useObservable(audioEnabled);
  const volume = useObservable(audioVolume);
  const squelch = useObservable(squelchDb);
  const [categoryFilter, setCategoryFilter] = useState<string>('all');
  const [activatingId, setActivatingId] = useState<string>('');

  const categories = ['all', ...Array.from(new Set(tasks.map((t) => t.category)))];
  const filteredTasks = tasks.filter((t) => categoryFilter === 'all' || t.category === categoryFilter);
  const smeterPct = Math.max(4, Math.min(100, Math.round(((status.s_meter_dbm + 125) / 85) * 100)));

  const activateTask = async (task: TaskRecipe): Promise<void> => {
    setActivatingId(task.id);
    try {
      const response = await apiClient.activateTask(task.id);
      if (response.status) {
        daemonStatus.set(response.status);
      } else {
        await refreshAllDaemonData();
      }
      pushToast('info', `Tuned ${task.title} at ${formatFrequencyHz(task.center_hz)}`);
    } catch (err: unknown) {
      pushToast('error', toFriendlyError(err));
    } finally {
      setActivatingId('');
    }
  };

  return (
    <section {...stylex.props(ourStyles.stack)} aria-label="Listen Tasks and Audio Monitor">
      <div {...stylex.props(ourStyles.panel, ourStyles.rowBetween)}>
        <div {...stylex.props(ourStyles.rowWrap)}>
          <button
            type="button"
            {...stylex.props(ourStyles.button, isAudioOn && ourStyles.buttonActive)}
            data-testid="listen.audio_toggle"
            aria-label="Toggle live audio monitor"
            title={TOOLTIPS.listenAudioToggle}
            onClick={() => toggleAudioMonitor(!isAudioOn)}
          >
            {isAudioOn ? 'Mute Audio' : 'Enable Audio'}
          </button>
          <span {...stylex.props(ourStyles.mono)}>{status.s_meter_dbm.toFixed(1)} dBm</span>
          <progress value={smeterPct} max={100} />
        </div>

        <div {...stylex.props(ourStyles.rowWrap)}>
          <label {...stylex.props(ourStyles.fieldLabel)} htmlFor="listen.volume_slider">Vol</label>
          <input id="listen.volume_slider" type="range" min="0" max="1" step="0.05" value={volume} data-testid="listen.volume_slider" onChange={(ev) => updateAudioVolume(Number(ev.target.value))} />
          <label {...stylex.props(ourStyles.fieldLabel)} htmlFor="listen.squelch_slider">Sq</label>
          <input id="listen.squelch_slider" type="range" min="-120" max="-20" step="1" value={squelch} data-testid="listen.squelch_slider" onChange={(ev) => updateSquelch(Number(ev.target.value))} />
          <select
            value={categoryFilter}
            data-testid="listen.category_select"
            aria-label="Filter listening tasks by category"
            title={TOOLTIPS.listenCategory}
            onChange={(ev) => setCategoryFilter(ev.target.value)}
          >
            {categories.map((cat) => (
              <option key={cat} value={cat}>{cat}</option>
            ))}
          </select>
          <button type="button" {...stylex.props(ourStyles.button)} data-testid="listen.refresh_tasks" aria-label="Refresh task suitability" title={TOOLTIPS.listenRefresh} onClick={() => void refreshAllDaemonData()}>Refresh</button>
        </div>
      </div>

      <div {...stylex.props(ourStyles.gridCards)} data-testid="listen.task_grid">
        {filteredTasks.map((task) => (
          <article key={task.id} {...stylex.props(ourStyles.panel)}>
            <div {...stylex.props(ourStyles.rowBetween)}>
              <strong>{task.title}</strong>
              <span
                {...stylex.props(
                  ourStyles.badge,
                  task.suitability === 'wont_work'
                    ? ourStyles.badgeDanger
                    : ourStyles.badgeOk,
                )}
              >
                {task.status_chip || 'Ready'}
              </span>
            </div>
            <span {...stylex.props(ourStyles.mono)}>
              {formatFrequencyHz(task.center_hz)} | {task.mode}
            </span>
            <span {...stylex.props(ourStyles.muted)}>{task.summary}</span>
            <button
              type="button"
              {...stylex.props(ourStyles.button, ourStyles.buttonPrimary)}
              disabled={activatingId === task.id}
              data-testid="listen.activate_task"
              data-item={task.id}
              aria-label={`Activate ${task.title}`}
              title={`Tune ${formatFrequencyHz(task.center_hz)} (${task.mode})`}
              onClick={() => void activateTask(task)}
            >
              {activatingId === task.id ? 'Tuning...' : 'Tune Task'}
            </button>
          </article>
        ))}
      </div>
    </section>
  );
}
