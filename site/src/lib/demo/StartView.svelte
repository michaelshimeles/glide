<script lang="ts">
	import Dashboard from '#lib/ui/Dashboard.svelte';
	import Rail from './Rail.svelte';
	import TrafficLights from '#lib/ui/TrafficLights.svelte';
	import { DESK, STAGE } from './script.js';

	/** Glide's start window (`home.rs`), in points: toolbar, live preview, settings and record bar. */
	let {
		window,
		pressed = null,
		t
	}: { window: number; pressed?: 'window' | 'record' | null; t: number } = $props();

	let chosen = $derived(window > 0.5);
	const meter = (seed: number) => 0.52 + 0.1 * Math.sin(t / 130 + seed) + 0.06 * Math.sin(t / 47 + seed * 3);
</script>

{#snippet toggle(label: string, on: boolean)}
	<div class="check">
		{label}<span class={['box', { on }]}></span>
	</div>
{/snippet}

{#snippet combo(label: string)}
	<span class="combo">
		{label}
		<svg viewBox="0 0 8 5"><path d="M0 0h8L4 5z" /></svg>
	</span>
{/snippet}

<div class="start">
	<div class="toolbar">
		<TrafficLights />
		<span class="title">New recording <svg viewBox="0 0 8 5"><path d="M.8.8 4 4 7.2.8" /></svg></span>
		<svg class="settings" viewBox="0 0 20 20" aria-hidden="true">
			<circle cx="10" cy="10" r="2.5" />
			<circle cx="10" cy="10" r="6.5" />
			<path d="M10 1v3m0 12v3M1 10h3m12 0h3M3.6 3.6l2 2m8.8 8.8 2 2M3.6 16.4l2-2m8.8-8.8 2-2" />
		</svg>
	</div>

	<div class="preview">
		<div class="screen" style:opacity={1 - window}>
			<div class="desktop" style:transform="scale({916 / STAGE.w})">
				<div class="desk" style:left="{DESK.x}px" style:top="{DESK.y}px" style:transform="scale({DESK.scale})">
					<Dashboard />
				</div>
			</div>
		</div>
		<div class="screen" style:opacity={window}>
			<div class="only"><Dashboard /></div>
		</div>
	</div>

	<Rail tab="capture" />
	<aside class="sidebar">
		<h4>Capture</h4>
		<div class="choice">
			<span class={{ on: !chosen }}>Display</span>
			<span class={{ on: chosen, pressed: pressed === 'window' }} data-target="window">Window</span>
			<span>Area</span>
			<span>iPhone/iPad</span>
		</div>
		<div class="row">
			{#if chosen}
				{@render combo('Dashboard')}
			{:else}
				{@render combo('Main display')}
			{/if}
		</div>
		{#if chosen}
			<div class="row"><span class="button">Select window…</span><span class="button">Refresh list</span></div>
			<div class="size">960 × 600 pt <span class="button">Resize</span></div>
		{/if}
		<h4>Camera and audio</h4>
		{@render toggle('Camera', false)}
		{@render toggle('Microphone', true)}
		<div class="device">{@render combo('System default')}</div>
		{@render toggle('System audio', true)}
		<h4>Recording</h4>
		{@render toggle('Record keystrokes', true)}
		<div class="rate">
			Countdown
			<div class="choice"><span>Off</span><span class="on">3 sec</span></div>
		</div>
		<div class="rate">
			Frame rate
			<div class="choice"><span>30 fps</span><span class="on">60 fps</span></div>
		</div>
		<div class="shortcuts">Keyboard shortcuts</div>
		{#if !chosen}
			<h4>Desktop</h4>
			{@render toggle('Hide desktop icons', false)}
			{@render toggle('Hide Dock', false)}
		{/if}
		<h4>Recent recordings</h4>
		<div class="row"><span class="button">Open recording…</span><span class="button">Show in Finder</span></div>
	</aside>

	<div class="controls">
		{#each ['Microphone', 'System'] as label, i (label)}
			<div class="meter">
				{label}
				<span class="level"><span style:width="{meter(i * 2.1) * 100}%"></span></span>
			</div>
		{/each}
		<span class="clock">
			<svg width="16" height="16" viewBox="0 0 16 16" aria-hidden="true">
				<circle cx="8" cy="8" r="6.5" /><path d="M8 4.5V8l2.5 1.5" />
			</svg>
			3 s
		</span>
		<span class={['record', { pressed: pressed === 'record' }]} data-target="record">
			<span></span>Record {chosen ? 'window' : 'display'}
		</span>
	</div>
</div>

<style>
	.start {
		position: absolute;
		inset: 0;
		background: var(--window);
		color: var(--text);
		font-size: 13px;
	}

	.toolbar {
		position: absolute;
		inset: 0 0 auto;
		display: flex;
		align-items: center;
		gap: 8px;
		height: 40px;
		padding-left: 88px;
		padding-right: 20px;
		border-bottom: 1px solid var(--separator);
	}

	.title {
		display: flex;
		align-items: center;
		gap: 6px;
		padding: 3px 8px;
		border-radius: 6px;
		font-weight: 600;
	}

	.title svg {
		width: 8px;
		height: 5px;
		fill: none;
		stroke: var(--text);
		stroke-width: 1.4;
	}

	.settings, .clock svg {
		fill: none;
		stroke: currentColor;
		stroke-linecap: round;
		stroke-width: 1.5;
	}

	.settings {
		margin-left: auto;
		width: 30px;
		height: 18px;
	}

	.preview {
		position: absolute;
		top: 40px;
		left: 0;
		width: 948px;
		height: 688px;
		background: var(--window);
	}

	.screen {
		position: absolute;
		inset: 16px;
		overflow: hidden;
		border-radius: 10px;
		background: var(--stage);
	}

	.desktop {
		position: absolute;
		top: calc((656px - 916px * 0.6) / 2);
		left: 0;
		width: 1200px;
		height: 720px;
		background:
			radial-gradient(circle farthest-corner at 50% 50%, rgba(64, 110, 255, 0.42), transparent 62%),
			radial-gradient(circle farthest-corner at 4% 112%, rgba(40, 200, 200, 0.26), transparent 60%),
			radial-gradient(circle farthest-corner at 104% 96%, rgba(130, 90, 255, 0.3), transparent 62%),
			linear-gradient(158deg, #121830 0%, #0a0d1a 46%, #0e1222 100%);
		transform-origin: 0 0;
	}

	.desk {
		position: absolute;
		width: 960px;
		height: 600px;
		overflow: hidden;
		border-radius: 10px;
		box-shadow: 0 20px 50px rgba(0, 0, 0, 0.5);
		transform-origin: 0 0;
	}

	.only {
		position: absolute;
		top: 60.5px;
		left: 30px;
		width: 960px;
		height: 600px;
		overflow: hidden;
		border-radius: 10px;
		transform: scale(0.891667);
		transform-origin: 0 0;
	}

	.sidebar {
		position: absolute;
		top: 40px;
		right: 0;
		bottom: 0;
		display: flex;
		flex-direction: column;
		width: 320px;
		padding: 20px;
		overflow: hidden;
		background: var(--sidebar);
	}

	.sidebar > * { flex-shrink: 0; }

	h4 {
		margin: 0 0 8px;
		font-size: 13px;
		font-weight: 600;
		line-height: 16px;
	}

	h4:not(:first-child) { margin-top: 16px; border-top: 1px solid var(--separator); padding-top: 16px; }
	.shortcuts { margin-top: 8px; line-height: 22px; }
	.shortcuts::before {
		content: '';
		display: inline-block;
		width: 6px;
		height: 6px;
		border: solid var(--secondary);
		border-width: 1.7px 1.7px 0 0;
		transform: rotate(45deg);
		margin: 0 10px 1px 5px;
	}
	.rate .choice { width: 128px; }

	.choice {
		display: flex;
		gap: 2px;
		padding: 2px;
		background: var(--field);
		border-radius: 7px;
	}

	.choice span {
		flex: 1 0 auto;
		height: 26px;
		border-radius: 6px;
		font-size: 12px;
		line-height: 26px;
		text-align: center;
		white-space: nowrap;
		transition:
			background-color 0.15s,
			filter 0.1s;
	}

	.rate .choice span { flex-basis: 0; }

	.choice .on {
		background: var(--segment);
		box-shadow: 0 1px 2px rgb(0 0 0 / 18%);
	}

	.choice .pressed {
		filter: brightness(0.82);
	}

	.row {
		display: flex;
		gap: 8px;
	}

	.choice + .row, .row + .row { margin-top: 8px; }
	.check + .check { margin-top: 4px; }
	.row .button { flex: 1; height: 30px; }
	.device { margin: 4px 0 16px; }
	.size { display: flex; align-items: center; gap: 8px; margin-top: 4px; font-size: 12px; }

	.combo {
		display: flex;
		flex: 1;
		align-items: center;
		justify-content: space-between;
		height: 30px;
		padding: 0 8px;
		border-radius: 6px;
		background: var(--control);
		box-shadow: inset 0 0 0 0.5px var(--control-edge);
	}

	.combo svg {
		width: 8px;
		height: 5px;
		fill: var(--text);
	}

	.button {
		display: grid;
		place-items: center;
		height: 24px;
		padding: 0 10px;
		border-radius: 6px;
		background: var(--control);
		box-shadow: inset 0 0 0 0.5px var(--control-edge);
		white-space: nowrap;
	}

	.check {
		display: flex;
		align-items: center;
		justify-content: space-between;
		height: 30px;
	}

	.box {
		width: 34px;
		height: 20px;
		padding: 2px;
		border-radius: 10px;
		background: var(--separator);
	}

	.box::after {
		content: '';
		display: block;
		width: 16px;
		height: 16px;
		border-radius: 50%;
		background: white;
	}

	.box.on { background: var(--accent); box-shadow: inset 0 0 0 1px var(--accent-line); }
	.box.on::after { transform: translateX(14px); background: var(--on-accent); }

	.rate {
		display: flex;
		align-items: center;
		justify-content: space-between;
		margin-top: 8px;
	}

	.controls {
		position: absolute;
		left: 214px;
		bottom: 16px;
		display: flex;
		align-items: center;
		height: 48px;
		padding: 8px;
		border-radius: 14px;
		box-shadow: inset 0 0 0 1px var(--control-edge);
		background: color-mix(in srgb, var(--window), white 5%);
	}

	.record {
		display: flex;
		align-items: center;
		justify-content: center;
		gap: 8px;
		width: 140px;
		height: 32px;
		border-radius: 8px;
		background: var(--text);
		color: var(--window);
		font-weight: 600;
		transition: scale 0.1s;
	}

	.record span {
		width: 9px;
		height: 9px;
		border-radius: 50%;
		background: #ff3b30;
	}

	.record.pressed {
		scale: 0.9;
	}

	.clock {
		display: flex;
		align-items: center;
		gap: 8px;
		padding-left: 20px;
		width: 76px;
		height: 18px;
		margin: 0 8px 0 12px;
		border-left: 1px solid var(--separator);
	}

	.meter {
		display: flex;
		align-items: center;
		justify-content: space-between;
		width: 118px;
		padding: 0 10px;
	}

	.meter:first-child {
		width: 146px;
		margin-right: 4px;
	}

	.level {
		width: 44px;
		height: 12px;
		overflow: hidden;
		mask: repeating-linear-gradient(90deg, black 0 2.5px, transparent 2.5px 4px);
		background: var(--control-edge);
	}

	.level span {
		display: block;
		height: 100%;
		background: linear-gradient(90deg, #34c759 0 78%, #ffd60a 78% 92%, #ff453a 92%);
		background-size: 44px 100%;
	}
</style>
