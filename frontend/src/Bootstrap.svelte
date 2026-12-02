<script lang="ts">
  import { invoke } from '@tauri-apps/api/core'
  import { listen } from '@tauri-apps/api/event'
  import { onMount } from 'svelte'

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
    OsDetection: 'os',
    RuntimeDownload: 'runtime dl',
    RuntimeChecksum: 'runtime checksum',
    RuntimeExtract: 'runtime extract',
    RuntimeInstall: 'runtime install',
    YtdlpDownload: 'yt-dlp dl',
    YtdlpInstall: 'yt-dlp install',
    VersionCheck: 'version',
  }

  let stageStatus = $state<Record<string, string>>({})
  let resultRows = $state<{ key: string; value: string }[]>([])
  let error = $state<string | null>(null)
  let finished = $state(false)
  let finishedAt = $state('')
  let elapsed = $state(0)

  onMount(() => {
    const isTauri = typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window

    let unlisten: (() => void) | null = null
    let doneUnlisten: (() => void) | null = null

    if (isTauri) {
      ;(async () => {
        try {
          // 先に listener を登録してから bootstrap を実行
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
            elapsed = ev.Finished.elapsed
            finished = true
            finishedAt = new Date().toLocaleString()
          }
        })
        doneUnlisten = await listen('bootstrap-done', () => {
          setTimeout(() => {
            window.dispatchEvent(new CustomEvent('bootstrap-done'))
          }, 1500)
        })

        // listener 登録後に bootstrap を実行
        await invoke('bootstrap')
      } catch (e) {
        console.error('listen failed', e)
        error = String(e)
        finished = true
      }
      })()
    } else {
      // ブラウザ (Tauri なし) では 2 秒後に自動遷移
      setTimeout(() => {
        window.dispatchEvent(new CustomEvent('bootstrap-done'))
      }, 2000)
    }

    return () => {
      if (unlisten) unlisten()
      if (doneUnlisten) doneUnlisten()
    }
  })

  function statusMarker(s: string): string {
    switch (s) {
      case 'success': return '✓'
      case 'skipped': return '↷'
      case 'failed': return '✗'
      case 'aborted': return '–'
      case 'running': return '●'
      default: return '·'
    }
  }

  function statusColor(s: string): string {
    switch (s) {
      case 'success': return 'text-green-600'
      case 'skipped': return 'text-gray-400'
      case 'failed': return 'text-red-600'
      case 'running': return 'text-yellow-600'
      default: return 'text-gray-400'
    }
  }
</script>

<main class="min-h-screen flex flex-col gap-3 sm:gap-4 p-3 sm:p-4 md:p-6 bg-slate-100 dark:bg-slate-900 text-slate-800 dark:text-slate-100">
  <div class="hidden sm:flex items-center justify-center py-2">
    <h1 class="text-xl sm:text-2xl md:text-3xl font-bold text-slate-700 dark:text-slate-200">匠 video downloader</h1>
  </div>

  <div class="flex flex-col gap-1">
    <h2 class="text-sm font-bold text-slate-600 dark:text-slate-300">PREFLIGHT</h2>
    {#each STAGES as stage}
      <div class="flex items-center gap-2 text-xs sm:text-sm">
        <span class="font-mono w-5 text-center {statusColor(stageStatus[stage] || 'pending')}">{statusMarker(stageStatus[stage] || 'pending')}</span>
        <span class="flex-1 truncate">{STAGE_LABELS[stage]}</span>
        <span class="text-xs {statusColor(stageStatus[stage] || 'pending')}">{(stageStatus[stage] || 'wait').toUpperCase()}</span>
      </div>
      {#if stageStatus[stage] === 'failed'}
        <div class="ml-7 text-xs text-red-600">↳ {error}</div>
      {/if}
    {/each}
  </div>

  {#if resultRows.length > 0}
    <div class="flex flex-col gap-1">
      <h2 class="text-sm font-bold text-slate-600 dark:text-slate-300">RUNTIME</h2>
      {#each resultRows as row}
        <div class="flex items-center gap-2 text-xs sm:text-sm">
          <span class="w-20 sm:w-24 text-slate-500 dark:text-slate-400 font-medium">{row.key}</span>
          <span class="text-sky-700 dark:text-sky-300 truncate">{row.value}</span>
        </div>
      {/each}
    </div>
  {/if}

  {#if finished}
    <div class="flex flex-col items-center gap-1 mt-2">
      <div class="text-lg sm:text-xl font-bold {error ? 'text-red-600' : 'text-green-600'}">
        {error ? 'FAILED' : 'READY'}
      </div>
      {#if error}
        <div class="text-xs text-red-600">{error}</div>
      {/if}
      <div class="text-xs text-slate-500 dark:text-slate-400">finished: {finishedAt} ({(elapsed / 1000).toFixed(1)}s)</div>
    </div>
  {/if}
</main>