<script lang="ts">
  import { Button } from '$lib/components/ui/button'
  import { invoke } from '@tauri-apps/api/core'
  import { onMount } from 'svelte'

  interface Props {
    optionsCommand: string
    onBack: () => void
    onrun?: (argv: string[]) => void
    urls?: string
    outputFolder?: string
  }

  let { optionsCommand, onBack, onrun, urls = $bindable(''), outputFolder = $bindable('') }: Props = $props()

  // urls and outputFolder are now $bindable props

  /// 表示用プレビューとは別に、実行用 argv 配列を組み立てる。
  /// フォルダや URL は 1 トークンとして保持し、再分割しない。
  function buildArgv(): string[] {
    const optionsTokens = optionsCommand.split(/\s+/).filter(Boolean)
    const urlLines = urls
      .split(/\n/)
      .map((line) => line.trim())
      .filter(Boolean)
    return [
      ...optionsTokens,
      ...(outputFolder ? ['--output-dir', outputFolder] : []),
      ...urlLines,
    ]
  }

  async function selectFolder() {
    try {
      const folder = await invoke<string | null>('select_folder')
      if (folder) {
        outputFolder = folder
      }
    } catch (e) {
      console.error('select_folder failed', e)
    }
  }

  const commandPreview = $derived(
    [optionsCommand, outputFolder ? `--output-dir "${outputFolder}"` : '', urls]
      .filter(Boolean)
      .join(' ')
  )
</script>

<main class="min-h-screen flex flex-col gap-3 sm:gap-4 p-3 sm:p-4 md:p-6 bg-slate-100 dark:bg-slate-900 text-slate-800 dark:text-slate-100">
  <h1 class="text-2xl font-bold">実行設定</h1>

  <!-- 出力フォルダ -->
  <div class="flex flex-col gap-2">
    <label class="text-sm font-medium" for="output-folder">出力フォルダ</label>
    <div class="flex gap-2">
      <input
        id="output-folder"
        class="flex-1 border rounded px-3 py-2 text-sm font-mono bg-white dark:bg-slate-800"
        bind:value={outputFolder}
        placeholder="C:\output"
      />
      <Button variant="outline" onclick={selectFolder}>📁</Button>
    </div>
  </div>

  <!-- URL 入力 -->
  <div class="flex flex-col gap-2 flex-1 min-h-0">
    <label class="text-sm font-medium" for="urls">URLs (1行1URL)</label>
    <textarea
      id="urls"
      class="flex-1 w-full min-h-[6rem] bg-white/70 dark:bg-slate-800/70 border border-slate-300 dark:border-slate-600 rounded-md p-2.5 font-mono text-xs sm:text-sm resize-none outline-none"
      bind:value={urls}
      placeholder="https://www.youtube.com/watch?v=..."
    ></textarea>
  </div>

  <!-- コマンドプレビュー -->
  <div class="flex flex-col gap-2">
    <span class="text-sm font-medium">実行コマンド</span>
    <pre class="bg-slate-200 dark:bg-slate-800 rounded p-3 text-xs sm:text-sm font-mono whitespace-pre-wrap break-all min-h-[3rem]">{commandPreview || '(コマンドがここに表示されます)'}</pre>
  </div>

  <!-- ナビゲーション -->
  <div class="flex justify-between items-center">
    <Button variant="secondary" onclick={onBack}>←</Button>
    <Button onclick={() => { if (onrun) onrun(buildArgv()) }}>▶ Run</Button>
  </div>
</main>