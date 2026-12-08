<script>
  import { invoke } from '@tauri-apps/api/core';
  import { open } from '@tauri-apps/plugin-dialog';
  import { formatBytes } from '../lib/format.js';

  let report = $state(null);
  let busy = $state(false);
  let error = $state(null);

  async function analyzeFolder() {
    error = null;
    let path;
    try {
      path = await open({ directory: true, multiple: false, title: 'Choose a folder to analyze' });
      if (typeof path !== 'string') return;
      busy = true;
      report = await invoke('analyze_folder', { path });
    } catch (e) {
      error = e instanceof Error ? e.message : String(e);
    } finally {
      busy = false;
    }
  }
</script>

<section class="prototype">
  <div class="intro">
    <p class="eyebrow">Phase 1 proof of concept</p>
    <h2>Rust folder analysis</h2>
    <p>Choose a folder to run the existing Rust scanner directly through a Tauri command.</p>
    <button onclick={analyzeFolder} disabled={busy}>
      {busy ? 'Analyzing…' : 'Choose folder and analyze'}
    </button>
  </div>

  {#if error}
    <p class="error" role="alert">{error}</p>
  {/if}

  {#if report}
    <div class="results">
      <p class="root" title={report.root}>{report.root}</p>
      <div class="stats">
        <div><strong>{report.total_files.toLocaleString()}</strong><span>Files</span></div>
        <div><strong>{formatBytes(report.total_bytes)}</strong><span>Total size</span></div>
        <div><strong>{report.project_count.toLocaleString()}</strong><span>Code projects</span></div>
      </div>
    </div>
  {/if}
</section>

<style>
  .prototype { max-width: 760px; width: 100%; margin: 48px auto; display: grid; gap: 20px; }
  .intro, .results { background: var(--surface); border: 1px solid var(--border); border-radius: var(--radius); padding: 24px; }
  .intro { display: flex; flex-direction: column; align-items: flex-start; gap: 12px; }
  .eyebrow { color: var(--accent); font-size: 0.75rem; font-weight: 700; letter-spacing: 0.08em; text-transform: uppercase; }
  h2 { font-size: 1.35rem; }
  .intro > p:not(.eyebrow) { color: var(--text-muted); line-height: 1.5; }
  button { background: var(--accent); border: 0; border-radius: var(--radius-sm); color: #fff; font-weight: 600; padding: 10px 16px; }
  button:disabled { cursor: wait; opacity: 0.65; }
  .error { color: var(--danger); }
  .root { color: var(--text-muted); font-family: var(--mono); overflow-wrap: anywhere; }
  .stats { display: grid; grid-template-columns: repeat(auto-fit, minmax(140px, 1fr)); gap: 12px; margin-top: 20px; }
  .stats div { display: flex; flex-direction: column; gap: 4px; }
  .stats strong { font-size: 1.2rem; }
  .stats span { color: var(--text-muted); font-size: 0.8rem; }
</style>
