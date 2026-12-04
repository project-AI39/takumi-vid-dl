<script lang="ts">
  interface Props {
    bootstrapDone?: boolean
    onnext?: () => void
  }

  import { invoke } from '@tauri-apps/api/core'
  import { listen } from '@tauri-apps/api/event'
  import { onMount } from 'svelte'
  import AppShell from '$lib/components/layout/AppShell.svelte'
  import { ArrowRight, Check, LoaderCircle, Minus, Server, X } from '@lucide/svelte'

  let { bootstrapDone = false, onnext }: Props = $props()

  interface ProgressEvent {
    StepStarted?: { step: string }
    StepCompleted?: { step: string; completion: string | { Failed: string } }
    ResultRow?: { row: { key: string; value: string } }
    Failed?: { message: string }
    Finished?: { elapsed: number }
    DownloadStarted?: { command: string }
    DownloadFinished?: { label: string }
  }

  const STAGES = [
    'OsDetection',
    'RuntimeDownload',
    'RuntimeChecksum',
    'RuntimeExtract',
    'RuntimeInstall',
    'YtdlpDownload',
    'YtdlpInstall',
    'VersionCheck',
  ]

  const STAGE_LABELS: Record<string, string> = {
    OsDetection: 'OS detection',
    RuntimeDownload: 'Runtime download',
    RuntimeChecksum: 'Runtime checksum',
    RuntimeExtract: 'Runtime extract',
    RuntimeInstall: 'Runtime install',
    YtdlpDownload: 'yt-dlp download',
    YtdlpInstall: 'yt-dlp install',
    VersionCheck: 'Version check',
  }

  // backend Stage::description が正本。表示短縮は意図的で文言一致は求めない。
  const STAGE_DESCRIPTIONS: Record<string, string> = {
    OsDetection: 'detect host platform',
    RuntimeDownload: 'fetch portable Node.js',
    RuntimeChecksum: 'verify downloaded archive',
    RuntimeExtract: 'unpack runtime archive',
    RuntimeInstall: 'place tools in runtime dir',
    YtdlpDownload: 'fetch yt-dlp binary',
    YtdlpInstall: 'place binary in runtime dir',
    VersionCheck: 'verify installed versions',
  }

  const RUNTIME_KEYS = [
    'platform',
    'runtime dir',
    'yt-dlp dir',
    'Node.js',
    'FFmpeg',
    'ffprobe',
    'yt-dlp',
  ]

  let stageStatus = $state<Record<string, string>>({})
  let resultRows = $state<{ key: string; value: string }[]>([])
  let error = $state<string | null>(null)
  let finished = $state(false)

  function markAllDone() {
    for (const stage of STAGES) stageStatus[stage] = 'success'
    stageStatus = { ...stageStatus }
  }

  onMount(() => {
    if (bootstrapDone) {
      markAllDone()
      finished = true
      return
    }

    const isTauri = typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window
    let unlisten: (() => void) | null = null

    if (isTauri) {
      ;(async () => {
        try {
          unlisten = await listen<ProgressEvent>('progress', (e) => {
            const ev = e.payload
            if (ev.StepStarted) {
              stageStatus[ev.StepStarted.step] = 'running'
              stageStatus = { ...stageStatus }
            } else if (ev.StepCompleted) {
              const { step, completion } = ev.StepCompleted
              if (typeof completion === 'string') {
                stageStatus[step] = completion.toLowerCase()
              } else if (completion && 'Failed' in completion) {
                stageStatus[step] = 'failed'
                error = completion.Failed
              }
              stageStatus = { ...stageStatus }
            } else if (ev.ResultRow) {
              resultRows = [...resultRows, ev.ResultRow.row]
            } else if (ev.Failed) {
              error = ev.Failed.message
            } else if (ev.Finished) {
              finished = true
            }
          })
          await invoke('bootstrap')
        } catch (e) {
          console.error('listen failed', e)
          error = String(e)
          finished = true
        }
      })()
    } else {
      setTimeout(() => {
        markAllDone()
        finished = true
      }, 300)
    }

    return () => {
      if (unlisten) unlisten()
    }
  })

  function statusLabel(s: string): string {
    switch (s) {
      case 'running': return 'running'
      case 'success': return 'done'
      case 'failed': return 'failed'
      case 'skipped':
      case 'aborted': return 'skipped'
      default: return 'pending'
    }
  }

  const completedCount = $derived(
    STAGES.filter((s) => {
      const st = stageStatus[s] || 'pending'
      return st !== 'pending' && st !== 'running'
    }).length,
  )
  const allPassed = $derived(completedCount === STAGES.length && !error)
  const runtimeKeys = $derived([
    ...RUNTIME_KEYS,
    ...resultRows.map((r) => r.key).filter((k) => !RUNTIME_KEYS.includes(k)),
  ])
  const runtimeValues = $derived(new Map(resultRows.map((r) => [r.key, r.value])))
  const runtimeCount = $derived(runtimeKeys.length)
  const totalSlots = $derived(STAGES.length + runtimeCount)

  let bootLayout: HTMLDivElement | undefined = $state()
  let rowHeight = $state(40)

  $effect(() => {
    if (!bootLayout) return
    const element = bootLayout
    const measure = () => {
      rowHeight = element.clientHeight / Math.max(1, totalSlots)
    }
    measure()
    const observer = new ResizeObserver(measure)
    observer.observe(element)
    return () => observer.disconnect()
  })
</script>

<AppShell step={0} title="PREFLIGHT">
  <div class="boot-layout" bind:this={bootLayout} style={`--row-h: ${rowHeight}px`}>
    <div class="steps" style={`flex: ${STAGES.length} 1 0`}>
      {#each STAGES as stage, i}
        {@const st = stageStatus[stage] || 'pending'}
        <div
          class="row"
          class:is-running={st === 'running'}
          class:is-success={st === 'success'}
          class:is-failed={st === 'failed'}
          title={statusLabel(st)}
        >
          <span class="row-num">
            {#if st === 'success'}
              <Check size={10} strokeWidth={2.6} />
            {:else if st === 'failed'}
              <X size={10} strokeWidth={2.6} />
            {:else if st === 'running'}
              <LoaderCircle size={10} class="spin" />
            {:else if st === 'skipped' || st === 'aborted'}
              <Minus size={10} strokeWidth={2.6} />
            {:else}
              {i + 1}
            {/if}
          </span>
          <span class="row-name">{STAGE_LABELS[stage]}</span>
          <span class="row-value">{STAGE_DESCRIPTIONS[stage]}</span>
        </div>
        {#if st === 'failed' && error}
          <div class="row-error">↳ {error}</div>
        {/if}
      {/each}
    </div>

    <div class="divider"></div>
    <div class="runtime-rows" style={`flex: ${runtimeCount} 1 0`}>
      {#each runtimeKeys as key}
        <div class="row">
          <span class="row-icon"><Server size={12} /></span>
          <span class="row-name">{key}</span>
          <span class="row-value mono">{runtimeValues.get(key) || '…'}</span>
        </div>
      {/each}
    </div>
  </div>

  {#snippet actions()}
    <button
      class="btn btn--primary btn--icon"
      disabled={!finished || !!error}
      onclick={() => onnext?.()}
      aria-label="Next"
      title="Next"
    >
      <ArrowRight size={12} />
    </button>
  {/snippet}
</AppShell>

<style>
  .boot-layout {
    display: flex;
    flex-direction: column;
    height: 100%;
    min-height: 0;
  }
  .steps {
    display: flex;
    flex-direction: column;
    min-height: 0;
  }
  .boot-layout .row,
  .boot-layout .runtime-rows .row {
    display: grid;
    grid-template-columns: calc(18px * var(--ui-scale)) minmax(0, 1fr) minmax(0, 1.3fr);
    align-items: center;
    gap: calc(8px * var(--ui-scale));
    min-height: 0;
    padding: 0 calc(4px * var(--ui-scale));
  }
  .boot-layout .runtime-rows .row {
    flex: 1 1 0;
  }
  .boot-layout .runtime-rows {
    overflow: hidden;
  }
  .steps .row {
    position: relative;
    flex: 1 1 0;
    border-radius: calc(3px * var(--ui-scale));
  }
  .steps .row.is-success {
    background: linear-gradient(90deg, var(--success-soft), transparent 70%);
  }
  .steps .row.is-running {
    background: linear-gradient(90deg, var(--accent-soft), transparent 70%);
  }
  .steps .row.is-failed {
    background: linear-gradient(90deg, var(--danger-soft), transparent 70%);
  }
  .row-name {
    min-width: 0;
    font-size: min(calc(11px * var(--ui-scale)), calc(var(--row-h) * 0.34));
    font-weight: 600;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .row-value {
    min-width: 0;
    color: var(--muted);
    font-size: min(calc(10px * var(--ui-scale)), calc(var(--row-h) * 0.3));
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .row-value.mono {
    font-family: var(--mono);
    color: var(--accent);
  }
</style>
