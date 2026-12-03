<script lang="ts">
  import { invoke } from '@tauri-apps/api/core'
  import { listen } from '@tauri-apps/api/event'
  import { onMount } from 'svelte'
  import { fade, scale } from 'svelte/transition'
  import { Card, CardHeader, CardTitle, CardDescription, CardContent } from '$lib/components/ui/card'
  import { Progress } from '$lib/components/ui/progress'
  import { Badge } from '$lib/components/ui/badge'
  import { ScrollArea } from '$lib/components/ui/scroll-area'
  import { Circle, Loader2, Check, X, Minus, Download, Server, Cpu, ShieldCheck } from '@lucide/svelte'
  import confetti from 'canvas-confetti'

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

  const STAGE_DESC: Record<string, string> = {
    OsDetection: 'Detect platform & architecture',
    RuntimeDownload: 'Fetch Python runtime',
    RuntimeChecksum: 'Verify SHA-256',
    RuntimeExtract: 'Extract archive',
    RuntimeInstall: 'Place runtime',
    YtdlpDownload: 'Fetch yt-dlp',
    YtdlpInstall: 'Install yt-dlp',
    VersionCheck: 'Verify versions',
  }

  let stageStatus = $state<Record<string, string>>({})
  let resultRows = $state<{ key: string; value: string }[]>([])
  let error = $state<string | null>(null)
  let finished = $state(false)
  let finishedAt = $state('')
  let elapsed = $state(0)
  let confettiFired = $state(false)

  $effect(() => {
    if (finished && !error && !confettiFired) {
      confettiFired = true
      confetti({ particleCount: 100, spread: 75, origin: { y: 0.65 }, colors: ['#6366f1', '#8b5cf6', '#10b981'] })
    }
  })

  onMount(() => {
    const isTauri = typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window

    let unlisten: (() => void) | null = null
    let doneUnlisten: (() => void) | null = null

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
          doneUnlisten = await listen('bootstrap-done', () => {
            setTimeout(() => {
              window.dispatchEvent(new CustomEvent('bootstrap-done'))
            }, 1500)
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
        window.dispatchEvent(new CustomEvent('bootstrap-done'))
      }, 2000)
    }

    return () => {
      if (unlisten) unlisten()
      if (doneUnlisten) doneUnlisten()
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
      case 'failed': return ''
      case 'running': return ''
      case 'skipped':
      case 'aborted': return ''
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

<main class="h-screen overflow-hidden flex items-start justify-center p-4 sm:p-6 bg-gradient-to-br from-indigo-50 via-white to-violet-50 dark:from-slate-950 dark:via-slate-900 dark:to-indigo-950 text-foreground">
  <div class="mx-auto w-full max-w-none px-4 sm:px-6 lg:px-10 py-6 sm:py-8 flex flex-col gap-6">
    <!-- Header -->
    <header class="flex items-center justify-between gap-4 rounded-2xl bg-gradient-to-r from-indigo-500/10 via-violet-500/10 to-transparent px-6 py-4 ring-1 ring-black/5 dark:ring-white/10">
      <div class="flex items-center gap-3">
        <div class="size-11 rounded-2xl bg-primary/10 ring-1 ring-primary/20 flex items-center justify-center shadow-sm">
          <Download class="size-5 text-primary" />
        </div>
        <div>
          <h1 class="text-2xl sm:text-3xl font-bold tracking-tight bg-gradient-to-r from-indigo-600 to-violet-600 dark:from-indigo-400 dark:to-violet-400 bg-clip-text text-transparent">匠 video downloader</h1>
          <p class="text-sm text-muted-foreground">Runtime bootstrap &amp; preflight checks</p>
        </div>
      </div>
      <Badge variant="outline" class="hidden sm:inline-flex">v0.1.0</Badge>
    </header>

    <!-- Grid: left column (progress/runtime/status) + right column (steps) -->
    <div class="grid grid-cols-1 lg:grid-cols-3 gap-6">
      <!-- Left column -->
      <div class="lg:col-span-1 flex flex-col gap-6">
        <!-- Progress card -->
        <Card class="shadow-xl border-0 bg-white/70 dark:bg-slate-900/70 backdrop-blur-md ring-1 ring-black/5 dark:ring-white/10">
          <CardHeader class="pb-3">
            <div class="flex items-center justify-between">
              <CardTitle class="text-base">Progress</CardTitle>
              <span class="text-2xl font-bold tabular-nums text-primary">{Math.round(progressValue)}%</span>
            </div>
            <CardDescription>{completedCount()} of {STAGES.length} stages complete</CardDescription>
          </CardHeader>
          <CardContent class="pt-0">
            <Progress value={progressValue} max={100} class="h-2.5 [&_[data-slot=progress-indicator]]:bg-gradient-to-r [&_[data-slot=progress-indicator]]:from-indigo-500 [&_[data-slot=progress-indicator]]:to-violet-500" />
          </CardContent>
        </Card>

        <!-- Runtime info card -->
        {#if resultRows.length > 0}
          <Card class="shadow-xl border-0 bg-white/70 dark:bg-slate-900/70 backdrop-blur-md ring-1 ring-black/5 dark:ring-white/10">
            <CardHeader class="pb-3">
              <div class="flex items-center gap-2">
                <Server class="size-4 text-primary" />
                <CardTitle class="text-base">Runtime</CardTitle>
              </div>
            </CardHeader>
            <CardContent class="pt-0">
              <ScrollArea class="h-40">
                <div class="flex flex-col gap-2">
                  {#each resultRows as row}
                    <div class="flex items-center justify-between gap-2 rounded-lg bg-muted/40 px-3 py-2">
                      <span class="text-xs font-medium text-muted-foreground shrink-0">{row.key}</span>
                      <span class="text-xs font-mono text-primary truncate">{row.value}</span>
                    </div>
                  {/each}
                </div>
              </ScrollArea>
            </CardContent>
          </Card>
        {/if}

        <!-- Status card -->
        {#if finished}
          <div in:fade={{ duration: 300 }}>
            <Card class="shadow-xl border-0 bg-white/70 dark:bg-slate-900/70 backdrop-blur-md ring-1 ring-black/5 dark:ring-white/10">
            <CardContent class="flex flex-col items-center gap-3 py-8">
              {#if error}
                <div class="size-16 rounded-full bg-red-500/10 flex items-center justify-center" in:scale={{ duration: 300 }}>
                  <X class="size-8 text-red-500" />
                </div>
                <div class="text-xl font-bold text-red-500">FAILED</div>
                <div class="text-xs text-red-500 text-center max-w-xs">{error}</div>
              {:else}
                <div class="size-16 rounded-full bg-emerald-500/10 flex items-center justify-center" in:scale={{ duration: 300 }}>
                  <Check class="size-8 text-emerald-500" />
                </div>
                <div class="text-xl font-bold text-emerald-500">READY</div>
              {/if}
              <div class="text-xs text-muted-foreground">finished: {finishedAt} ({(elapsed / 1000).toFixed(1)}s)</div>
            </CardContent>
          </Card>
          </div>
        {:else}
          <Card class="shadow-xl border-0 bg-white/70 dark:bg-slate-900/70 backdrop-blur-md ring-1 ring-black/5 dark:ring-white/10">
            <CardContent class="flex flex-col items-center gap-3 py-8 text-center">
              <div class="size-16 rounded-full bg-primary/10 flex items-center justify-center">
                <Cpu class="size-8 text-primary animate-pulse" />
              </div>
              <div class="text-sm font-medium text-muted-foreground">Bootstrapping runtime…</div>
            </CardContent>
          </Card>
        {/if}
      </div>

      <!-- Right column: steps -->
      <div class="lg:col-span-2">
        <Card class="shadow-xl border-0 bg-white/70 dark:bg-slate-900/70 backdrop-blur-md ring-1 ring-black/5 dark:ring-white/10 h-full">
          <CardHeader class="pb-3">
            <div class="flex items-center gap-2">
              <ShieldCheck class="size-4 text-primary" />
              <CardTitle class="text-base">Preflight Steps</CardTitle>
            </div>
            <CardDescription>8 stages · runtime &amp; yt-dlp setup</CardDescription>
          </CardHeader>
          <CardContent class="pt-0">
            <div class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-3 gap-3">
              {#each STAGES as stage, i}
                {@const st = stageStatus[stage] || 'pending'}
                {@const Icon = statusIcon(st)}
                <div
                  class="flex items-center gap-3 rounded-xl border border-border/60 bg-background/60 dark:bg-slate-800/40 px-4 py-3 transition-all duration-200 hover:shadow-md hover:border-primary/30 hover:scale-[1.02]"
                  in:fade={{ duration: 250, delay: i * 40 }}
                >
                  <div class="size-9 rounded-lg bg-muted/60 flex items-center justify-center shrink-0">
                    <Icon class="size-4 {iconClass(st)}" />
                  </div>
                  <div class="flex-1 min-w-0">
                    <div class="text-sm font-medium truncate">{STAGE_LABELS[stage]}</div>
                    <div class="text-[11px] text-muted-foreground truncate">{STAGE_DESC[stage]}</div>
                  </div>
                  <Badge variant={badgeVariant(st)} class={badgeClass(st)}>{st.toUpperCase()}</Badge>
                </div>
                {#if st === 'failed' && error}
                  <div class="sm:col-span-2 -mt-2 ml-2 text-xs text-red-500">↳ {error}</div>
                {/if}
              {/each}
            </div>
          </CardContent>
        </Card>
      </div>
    </div>
  </div>
</main>
" path">
D:\mycode\takumi-vid-dl\frontend\src\Bootstrap.svelte