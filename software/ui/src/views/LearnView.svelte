<script lang="ts">
  import { apiClient } from '../lib/api';
  import { pushToast, toFriendlyError } from '../lib/errors';
  import { activeView, refreshAllDaemonData, tuneRadio } from '../lib/stores';
  import { formatFrequencyHz, RF_LESSONS, TOOLTIPS, type LessonItem } from '../lib/strings';

  let selectedAnswers: Record<string, number> = {};
  let launchingId = '';

  $: answeredCount = Object.keys(selectedAnswers).length;
  $: correctCount = RF_LESSONS.filter(
    (lesson) => selectedAnswers[lesson.id] === lesson.correctIndex,
  ).length;

  async function launchLabExercise(lesson: LessonItem): Promise<void> {
    if (launchingId) {
      return;
    }
    launchingId = lesson.id;
    try {
      await apiClient.setSimScenario(lesson.scenarioId);
      await tuneRadio(lesson.practiceFreqHz, lesson.practiceMode);
      await refreshAllDaemonData();
      pushToast('info', `Loaded lab ${lesson.title} in OUR-Sim`);
      activeView.set(lesson.id === 'lesson_hardfloor_1215' ? 'transmit' : 'explore');
    } catch (err: unknown) {
      pushToast('error', toFriendlyError(err));
    } finally {
      launchingId = '';
    }
  }

  function pickAnswer(lessonId: string, choiceIdx: number): void {
    selectedAnswers = { ...selectedAnswers, [lessonId]: choiceIdx };
  }
</script>

<section class="stack" aria-label="Guided RF Learning and Quiz">
  <div class="panel row-wrap" style="justify-content: space-between;">
    <div class="stack" style="gap: 0.2rem;">
      <h2 style="margin: 0;">Learn RF &amp; Safe Operations</h2>
      <span class="muted-text">
        Launch guided OUR-Sim lab scenarios safely with zero RF emission, then test understanding below.
      </span>
    </div>
    <div class="row-wrap">
      <span class="badge badge-accent" data-testid="learn.score_badge">
        Quiz Score: {correctCount} / {RF_LESSONS.length} ({answeredCount} answered)
      </span>
      {#if answeredCount > 0}
        <button
          type="button"
          data-testid="learn.reset_quiz"
          aria-label="Reset RF Quiz Answers"
          title={TOOLTIPS.learnResetQuiz}
          on:click={() => (selectedAnswers = {})}
        >
          Reset Quiz
        </button>
      {/if}
    </div>
  </div>

  <div class="stack" data-testid="learn.lessons_list">
    {#each RF_LESSONS as lesson (lesson.id)}
      <article class="panel stack">
        <div class="row-wrap" style="justify-content: space-between;">
          <div class="row-wrap">
            <strong>{lesson.title}</strong>
            <span class="badge badge-neutral">{lesson.level.toUpperCase()}</span>
          </div>
          <button
            type="button"
            class="btn-primary"
            disabled={launchingId === lesson.id}
            data-testid="learn.launch_lesson"
            data-item={lesson.id}
            aria-label={`Launch OUR-Sim practice lab for ${lesson.title}`}
            title={`Run ${lesson.title} in OUR-Sim`}
            on:click={() => launchLabExercise(lesson)}
          >
            {launchingId === lesson.id
              ? 'Loading Sim...'
              : `Practice in OUR-Sim (${formatFrequencyHz(lesson.practiceFreqHz)})`}
          </button>
        </div>

        <span>{lesson.summary}</span>

        <div class="panel-elevated stack">
          <strong>Check Question: {lesson.question}</strong>
          <div class="stack">
            {#each lesson.choices as choiceText, choiceIdx (`${lesson.id}_c_${choiceIdx}`)}
              <button
                type="button"
                class={selectedAnswers[lesson.id] === choiceIdx ? 'btn-active' : ''}
                style="justify-content: flex-start; text-align: left;"
                data-testid="learn.answer_choice"
                data-item={`${lesson.id}_${choiceIdx}`}
                aria-label={`Select quiz option ${choiceIdx + 1} for ${lesson.title}`}
                title={TOOLTIPS.learnSelectAnswer}
                on:click={() => pickAnswer(lesson.id, choiceIdx)}
              >
                {choiceText}
              </button>
            {/each}
          </div>

          {#if selectedAnswers[lesson.id] !== undefined}
            <div
              class={selectedAnswers[lesson.id] === lesson.correctIndex ? 'badge badge-rx' : 'badge badge-warn'}
              data-testid="learn.feedback_box"
              data-item={lesson.id}
            >
              {selectedAnswers[lesson.id] === lesson.correctIndex ? 'Correct: ' : 'Review: '}
              {lesson.explanation}
            </div>
          {/if}
        </div>
      </article>
    {/each}
  </div>
</section>
