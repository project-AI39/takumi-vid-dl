<script lang="ts">
  import { invoke } from '@tauri-apps/api/core'
  import { onMount } from 'svelte'

  interface Props {
    onnext?: (command: string) => void
    onrecheck?: () => void
  }

  let { onnext, onrecheck }: Props = $props()

  interface OptionEntry {
    section: string
    short: string | null
    long: string
    metavar: string | null
    description: string[]
  }

  let command = $state('')
  let options = $state<OptionEntry[]>([])
  let templates = $state<string[]>([])
  // App は bootstrap-done 後にのみ Options をマウントするため、初期値は true。
  // bootstrap 失敗時は Bootstrap 画面が遷移しないのでここには来ない。
  // ボタンの disabled={!bootstrapDone} 結合は仕様のゲート契約として残す。
  let bootstrapDone = $state(true)

  // overlay state
  let overlayOpen = $state(false)
  let showList = $state(true)

  onMount(() => {
    ;(async () => {
      try {
        options = await invoke<OptionEntry[]>('fetch_ytdlp_help')
      } catch (e) {
        console.error('fetch_ytdlp_help failed', e)
      }
      try {
        templates = await invoke<string[]>('load_templates')
      } catch (e) {
        console.error('load_templates failed', e)
      }
    })()
  })

  function insertTemplate(text: string) {
    if (!text.trim()) return
    command = command + (command ? '\n' : '') + text
    overlayOpen = false
  }

  function openList() {
    showList = true
    overlayOpen = true
  }

  function openTpl() {
    showList = false
    overlayOpen = true
  }

  function insertOption(opt: OptionEntry) {
    const flag = `--${opt.long}`
    const placeholder = opt.metavar ? ` <${opt.metavar}>` : ''
    command = command + (command ? ' ' : '') + flag + placeholder
    overlayOpen = false
  }
</script>

<main class="min-h-screen flex flex-col gap-3 sm:gap-4 p-3 sm:p-4 md:p-6 bg-slate-100 dark:bg-slate-900 text-slate-800 dark:text-slate-100">
  <div class="flex flex-col gap-2 flex-1 min-h-0">
    <div class="flex justify-between items-center">
      <span class="font-bold text-sm sm:text-base">コマンド</span>
      <div class="flex gap-2">
        <button
          class="w-8 h-7 sm:w-9 sm:h-8 rounded bg-blue-700 text-white font-bold flex items-center justify-center hover:bg-blue-800 text-sm sm:text-base"
          title="スクロールリストを開く"
          onclick={openList}
        >☰</button>
        <button
          class="w-8 h-7 sm:w-9 sm:h-8 rounded bg-green-700 text-white font-bold flex items-center justify-center hover:bg-green-800 text-sm sm:text-base"
          title="myテンプレートを開く"
          onclick={openTpl}
        >⧉</button>
      </div>
    </div>
    <textarea
      class="flex-1 w-full min-h-[6rem] sm:min-h-[8rem] bg-white/70 dark:bg-slate-800/70 border border-slate-300 dark:border-slate-600 rounded-md p-2 sm:p-2.5 font-mono text-xs sm:text-sm text-slate-800 dark:text-slate-100 resize-none outline-none"
      bind:value={command}
      placeholder="ここに複数行のコマンドを入力..."
    ></textarea>
    <div class="flex justify-between items-center gap-2">
      <button
        class="w-10 h-8 sm:w-12 sm:h-9 rounded bg-amber-600 text-white font-bold flex items-center justify-center hover:bg-amber-700 disabled:opacity-50 text-sm sm:text-base"
        title="ランタイム再チェック"
        disabled={!bootstrapDone}
        onclick={() => { if (onrecheck) onrecheck() }}
      >↻</button>
      <button
        class="w-10 h-8 sm:w-12 sm:h-9 rounded bg-blue-600 text-white font-bold flex items-center justify-center hover:bg-blue-700 disabled:opacity-50 text-sm sm:text-base"
        title="次に進む"
        onclick={() => {
          if (!bootstrapDone && !confirm('bootstrap が未完了です。続行しますか?')) return
          if (onnext) onnext(command)
        }}
      >→</button>
    </div>
  </div>

  <!-- overlay -->
  {#if overlayOpen}
    <!-- svelte-ignore a11y_click_events_have_key_events -->
    <!-- svelte-ignore a11y_no_static_element_interactions -->
    <div
      class="fixed inset-0 bg-slate-900/50 flex items-center justify-center p-3 sm:p-6 z-10"
      role="button"
      tabindex="0"
      onclick={() => (overlayOpen = false)}
      onkeydown={(e) => { if (e.key === 'Escape' || e.key === 'Enter' || e.key === ' ') overlayOpen = false }}
    >
      <div
        class="flex flex-col w-full max-w-[min(90vw,800px)] h-[min(80vh,600px)] rounded-lg overflow-hidden shadow-2xl"
        onclick={(e) => e.stopPropagation()}
      >
        {#if showList}
          <div class="flex flex-col flex-1 min-h-0 p-2 sm:p-3 bg-sky-100 dark:bg-sky-900 text-sky-800 dark:text-sky-100">
            <div class="font-bold mb-1 text-sm sm:text-base">スクロールリスト</div>
            <div class="flex-1 overflow-y-auto mt-1.5 bg-white/50 dark:bg-slate-800/50 rounded">
              {#each options as opt}
                <div class="flex items-start justify-between gap-2 px-2 sm:px-2.5 py-1.5 sm:py-2 border-b border-sky-700/15 hover:bg-white/85 dark:hover:bg-slate-700/50">
                  <div class="flex-1 min-w-0 flex flex-col gap-0.5">
                    <div class="text-xs sm:text-sm font-bold font-mono">{opt.metavar ? `--${opt.long} ${opt.metavar}` : `--${opt.long}`}</div>
                    <div class="text-[10px] sm:text-xs font-normal leading-tight text-sky-900 dark:text-sky-200 whitespace-pre-wrap">{opt.description.join(' ')}</div>
                  </div>
                  <button
                    class="bg-sky-700 text-white rounded px-2 py-1 sm:px-2.5 sm:py-1.5 text-xs font-bold whitespace-nowrap shrink-0 hover:bg-sky-800"
                    title="確定"
                    onclick={() => insertOption(opt)}
                  >✓</button>
                </div>
              {/each}
            </div>
          </div>
        {:else}
          <div class="flex flex-col flex-1 min-h-0 p-2 sm:p-3 bg-green-100 dark:bg-green-900 text-green-800 dark:text-green-100">
            <div class="font-bold mb-1 text-sm sm:text-base">myテンプレート ({templates.length}件)</div>
            <div class="flex-1 overflow-y-auto mt-1.5 bg-white/50 dark:bg-slate-800/50 rounded">
              {#each templates as tpl}
                <div class="flex items-start justify-between gap-2 px-2 sm:px-2.5 py-1.5 sm:py-2 border-b border-green-700/15 hover:bg-white/85 dark:hover:bg-slate-700/50">
                  <span class="flex-1 text-[10px] sm:text-xs font-normal leading-tight whitespace-pre-wrap">{tpl}</span>
                  <button
                    class="bg-green-700 text-white rounded px-2 py-1 sm:px-2.5 sm:py-1.5 text-xs font-bold whitespace-nowrap shrink-0 hover:bg-green-800"
                    title="確定"
                    onclick={() => insertTemplate(tpl)}
                  >✓</button>
                </div>
              {/each}
              {#if templates.length === 0}
                <div class="px-2 py-3 text-xs text-green-900/70 dark:text-green-200/70">テンプレートがありません</div>
              {/if}
            </div>
          </div>
        {/if}
      </div>
    </div>
  {/if}
</main>