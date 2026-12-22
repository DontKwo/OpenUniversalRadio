import React, { useState } from 'react';
import * as stylex from '@stylexjs/stylex';
import { apiClient } from '../lib/api';
import { pushToast, toFriendlyError } from '../lib/errors';
import { activeView, refreshAllDaemonData, tuneRadio } from '../lib/stores';
import { formatFrequencyHz, RF_LESSONS, TOOLTIPS, type LessonItem } from '../lib/strings';
import { ourStyles } from '../styles';

export function LearnView(): React.ReactElement {
  const [selectedAnswers, setSelectedAnswers] = useState<Record<string, number>>({});
  const [launchingId, setLaunchingId] = useState<string>('');

  const answeredCount = Object.keys(selectedAnswers).length;
  const correctCount = RF_LESSONS.filter((l) => selectedAnswers[l.id] === l.correctIndex).length;

  const launchLab = async (lesson: LessonItem): Promise<void> => {
    setLaunchingId(lesson.id);
    try {
      await apiClient.setSimScenario(lesson.scenarioId);
      await tuneRadio(lesson.practiceFreqHz, lesson.practiceMode);
      await refreshAllDaemonData();
      pushToast('info', `Loaded lab ${lesson.title} in OUR-Sim`);
      activeView.set(lesson.id === 'lesson_hardfloor_1215' ? 'transmit' : 'explore');
    } catch (err: unknown) {
      pushToast('error', toFriendlyError(err));
    } finally {
      setLaunchingId('');
    }
  };

  return (
    <section {...stylex.props(ourStyles.stack)} aria-label="Guided RF Learning and Quiz">
      <div {...stylex.props(ourStyles.panel, ourStyles.rowBetween)}>
        <div>
          <h2>Learn RF &amp; Safe Operations</h2>
          <span {...stylex.props(ourStyles.muted)}>
            Launch guided OUR-Sim lab scenarios safely with zero RF emission, then test understanding below.
          </span>
        </div>
        <div {...stylex.props(ourStyles.rowWrap)}>
          <span {...stylex.props(ourStyles.badge, ourStyles.badgeAccent)} data-testid="learn.score_badge">
            Quiz Score: {correctCount} / {RF_LESSONS.length} ({answeredCount} answered)
          </span>
          {answeredCount > 0 ? (
            <button
              type="button"
              {...stylex.props(ourStyles.button)}
              data-testid="learn.reset_quiz"
              aria-label="Reset RF quiz answers"
              title={TOOLTIPS.learnResetQuiz}
              onClick={() => setSelectedAnswers({})}
            >
              Reset Quiz
            </button>
          ) : null}
        </div>
      </div>

      <div {...stylex.props(ourStyles.stack)} data-testid="learn.lessons_list">
        {RF_LESSONS.map((lesson) => {
          const picked = selectedAnswers[lesson.id];
          return (
            <article key={lesson.id} {...stylex.props(ourStyles.panel)}>
              <div {...stylex.props(ourStyles.rowBetween)}>
                <div {...stylex.props(ourStyles.rowWrap)}>
                  <strong>{lesson.title}</strong>
                  <span {...stylex.props(ourStyles.badge)}>{lesson.level.toUpperCase()}</span>
                </div>
                <button
                  type="button"
                  {...stylex.props(ourStyles.button, ourStyles.buttonPrimary)}
                  disabled={launchingId === lesson.id}
                  data-testid="learn.launch_lesson"
                  data-item={lesson.id}
                  aria-label={`Launch practice lab for ${lesson.title}`}
                  title={`Run ${lesson.title} (${formatFrequencyHz(lesson.practiceFreqHz)})`}
                  onClick={() => void launchLab(lesson)}
                >
                  {launchingId === lesson.id ? 'Loading Lab...' : 'Run in OUR-Sim'}
                </button>
              </div>
              <span>{lesson.summary}</span>
              <strong>{lesson.question}</strong>
              <div {...stylex.props(ourStyles.stack)}>
                {lesson.choices.map((choice, cIdx) => (
                  <button
                    key={`${lesson.id}_c_${cIdx}`}
                    type="button"
                    {...stylex.props(ourStyles.button, picked === cIdx && ourStyles.buttonActive)}
                    data-testid="learn.answer_choice"
                    data-item={`${lesson.id}_${cIdx}`}
                    aria-label={choice}
                    title={TOOLTIPS.learnSelectAnswer}
                    onClick={() => setSelectedAnswers((prev) => ({ ...prev, [lesson.id]: cIdx }))}
                  >
                    {choice}
                  </button>
                ))}
              </div>
              {picked !== undefined ? (
                <div {...stylex.props(ourStyles.panelElevated)}>
                  <strong>{picked === lesson.correctIndex ? 'Correct: ' : 'Note: '}</strong>
                  {lesson.explanation}
                </div>
              ) : null}
            </article>
          );
        })}
      </div>
    </section>
  );
}
