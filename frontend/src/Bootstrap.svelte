<script lang="ts">
  interface Props {
    bootstrapDone?: boolean
    onnext?: () => void
  }

  import { invoke } from '@tauri-apps/api/core'
  import { listen } from '@tauri-apps/api/event'
  import { onMount } from 'svelte'
  import { Card, CardHeader, CardTitle, CardDescription, CardContent } from '$lib/components/ui/card'
  import { Progress } from '$lib/components/ui/progress'
  import { Badge } from '$lib/components/ui/badge'
  import { ScrollArea } from '$lib/components/ui/scroll-area'
  import { Circle, Loader2, Check, X, Minus, Download, Server, Cpu, ShieldCheck } from '@lucide/svelte'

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

  let stageStatus = $state<Record<string, string>>({})
  let resultRows = $state<{ key: string; value: string }[]>([])
  let error = $state<string | null>(null)
  let finished = $state(false)
  let finishedAt = $state('')
  let elapsed = $state(0)

  onMount(() => {
    if (bootstrapDone) {
      finished = true
      finishedAt = new Date().toLocaleString()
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
              elapsed = ev.Finished.elapsed
              finished = true
              finishedAt = new Date().toLocaleString()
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
        finished = true
        finishedAt = new Date().toLocaleString()
      }, 2000)
    }

    return () => {
      if (unlisten) unlisten()
    }
  })

  function statusIcon(s: string) {
    switch (s) {
      case 'running': return Loader2
      case 'success': return Check
      case 'failed': return X
      case 'skipped':
      case 'aborted': return Minus
      default: return Circle
    }
  }

  function iconClass(s: string): string {
    switch (s) {
      case 'running': return 'text-primary animate-spin'
      case 'success': return 'text-emerald-500'
      case 'failed': return 'text-red-500'
      case 'skipped':
      case 'aborted': return 'text-muted-foreground'
      default: return 'text-muted-foreground/50'
    }
  }

  function badgeVariant(s: string): 'default' | 'secondary' | 'destructive' | 'outline' {
    switch (s) {
      case 'success': return 'default'
      case 'failed': return 'destructive'
      case 'running': return 'default'
      case 'skipped':
      case 'aborted': return 'secondary'
      default: return 'outline'
    }
  }

  function badgeClass(s: string): string {
    switch (s) {
      case 'success': return 'bg-emerald-500/15 text-emerald-600 dark:text-emerald-400 border-emerald-500/30'
      default: return 'text-muted-foreground'
    }
  }

  function completedCount(): number {
    return STAGES.filter((s) => {
      const st = stageStatus[s] || 'pending'
      return st !== 'pending' && st !== 'running'
    }).length
  }

  const progressValue = $derived((completedCount() / STAGES.length) * 100)
</script>

<main class="h-screen overflow-hidden flex flex-col bg-gradient-to-br from-indigo-50 via-white to-violet-50 dark:from-slate-950 dark:via-slate-900 dark:to-indigo-950 text-foreground">
  <!-- Header -->
  <header class="flex items-center justify-between gap-3 px-4 py-2 shrink-0">
    <div class="flex items-center gap-2">
      <div class="size-8 rounded-xl bg-primary/10 ring-1 ring-primary/20 flex items-center justify-center">
        <Download class="size-4 text-primary" />
      </div>
      <div>
        <h1 class="text-lg font-bold tracking-tight bg-gradient-to-r from-indigo-600 to-violet-600 dark:from-indigo-400 dark:to-violet-400 bg-clip-text text-transparent">匠 video downloader</h1>
        <p class="text-[10px] text-muted-foreground">Runtime bootstrap & preflight</p>
      </div>
    </div>
    <Badge variant="outline" class="text-[10px]">v0.1.0</Badge>
  </header>

  <!-- Content: 2 columns -->
  <div class="flex-1 min-h-0 grid grid-cols-1 lg:grid-cols-3 gap-3 px-4 pb-2">
    <!-- Left column: progress + runtime + status -->
    <div class="lg:col-span-1 flex flex-col gap-2 min-h-0">
      <!-- Progress -->
      <Card class="shadow-sm border-0 bg-white/70 dark:bg-slate-900/70 backdrop-blur-md ring-1 ring-black/5 dark:ring-white/10 shrink-0">
        <CardContent class="py-2 px-3">
          <div class="flex items-center justify-between mb-1">
            <span class="text-xs font-medium">Progress</span>
            <span class="text-sm font-bold tabular-nums text-primary">{Math.round(progressValue)}%</span>
          </div>
          <Progress value={progressValue} max={100} class="h-1.5 [&_[data-slot=progress-indicator]]:bg-gradient-to-r [&_[data-slot=progress-indicator]]:from-indigo-500 [&_[data-slot=progress-indicator]]:to-violet-500" />
          <p class="text-[10px] text-muted-foreground mt-1">{completedCount()} / {STAGES.length} stages</p>
        </CardContent>
      </Card>

      <!-- Runtime (scrollable) -->
      {#if resultRows.length > 0}
        <Card class="shadow-sm border-0 bg-white/70 dark:bg-slate-900/70 backdrop-blur-md ring-1 ring-black/5 dark:ring-white/10 flex-1 min-h-0">
          <CardHeader class="py-1.5 px-3">
            <div class="flex items-center gap-1.5">
              <Server class="size-3 text-primary" />
              <CardTitle class="text-xs">Runtime</CardTitle>
            </div>
          </CardHeader>
          <CardContent class="pt-0 px-3 pb-2 min-h-0">
            <ScrollArea class="h-full">
              <div class="flex flex-col gap-1">
                {#each resultRows as row}
                  <div class="flex items-center justify-between gap-2 rounded bg-muted/40 px-2 py-1">
                    <span class="text-[10px] font-medium text-muted-foreground shrink-0">{row.key}</span>
                    <span class="text-[10px] font-mono text-primary truncate">{row.value}</span>
                  </div>
                {/each}
              </div>
            </ScrollArea>
          </CardContent>
        </Card>
      {/if}

      <!-- Status -->
      {#if finished}
        <Card class="shadow-sm border-0 bg-white/70 dark:bg-slate-900/70 backdrop-blur-md ring-1 ring-black/5 dark:ring-white/10 shrink-0">
          <CardContent class="py-2 px-3 flex items-center justify-center gap-2">
            {#if error}
              <X class="size-4 text-red-500" />
              <span class="text-xs font-bold text-red-500">FAILED</span>
            {:else}
              <Check class="size-4 text-emerald-500" />
              <span class="text-xs font-bold text-emerald-500">READY</span>
            {/if}
            <span class="text-[10px] text-muted-foreground ml-auto">{(elapsed / 1000).toFixed(1)}s</span>
          </CardContent>
        </Card>
      {:else}
        <Card class="shadow-sm border-0 bg-white/70 dark:bg-slate-900/70 backdrop-blur-md ring-1 ring-black/5 dark:ring-white/10 shrink-0">
          <CardContent class="py-2 px-3 flex items-center justify-center gap-2">
            <Cpu class="size-4 text-primary animate-pulse" />
            <span class="text-xs text-muted-foreground">Bootstrapping…</span>
          </CardContent>
        </Card>
      {/if}

      <!-- Next button -->
      <div class="shrink-0 flex justify-end">
        <button
          class="px-4 py-1.5 rounded-lg bg-blue-600 text-white text-xs font-bold hover:bg-blue-700 disabled:opacity-50 disabled:cursor-not-allowed"
          disabled={!finished || !!error}
          onclick={() => { if (onnext) onnext() }}
        >次へ →</button>
      </div>
    </div>

    <!-- Right column: steps (scrollable) -->
    <div class="lg:col-span-2 min-h-0">
      <Card class="shadow-sm border-0 bg-white/70 dark:bg-slate-900/70 backdrop-blur-md ring-1 ring-black/5 dark:ring-white/10 h-full">
        <CardHeader class="py-1.5 px-3">
          <div class="flex items-center gap-1.5">
            <ShieldCheck class="size-3 text-primary" />
            <CardTitle class="text-xs">Preflight Steps</CardTitle>
          </div>
          <CardDescription class="text-[10px]">8 stages · runtime & yt-dlp setup</CardDescription>
        </CardHeader>
        <CardContent class="pt-0 px-3 pb-2 min-h-0">
          <ScrollArea class="h-full">
            <div class="grid grid-cols-1 sm:grid-cols-2 gap-2">
              {#each STAGES as stage}
                {@const st = stageStatus[stage] || 'pending'}
                {@const Icon = statusIcon(st)}
                <div class="flex items-center gap-2 rounded-lg border border-border/60 bg-background/60 dark:bg-slate-800/40 px-2 py-1.5">
                  <Icon class="size-3.5 shrink-0 {iconClass(st)}" />
                  <div class="flex-1 min-w-0">
                    <div class="text-xs font-medium truncate">{STAGE_LABELS[stage]}</div>
                  </div>
                  <Badge variant={badgeVariant(st)} class="text-[9px] px-1.5 py-0 {badgeClass(st)}">{st.toUpperCase()}</Badge>
                </div>
                {#if st === 'failed' && error}
                  <div class="sm:col-span-2 text-[10px] text-red-500 ml-1">↳ {error}</div>
                {/if}
              {/each}
            </div>
          </ScrollArea>
        </CardContent>
      </Card>
    </div>
  </div>
</main>
" path">
D:\mycode\takumi-vid-dl\frontend\src\Bootstrap.svelte