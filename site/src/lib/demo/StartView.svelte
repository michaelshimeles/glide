<script lang="ts">
	import Dashboard from '#lib/ui/Dashboard.svelte';
	import Icon from '#lib/ui/Icon.svelte';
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
		<Icon name="angle-down" size={12} class="chevron" />
	</span>
{/snippet}

<div class="start">
	<div class="toolbar">
		<TrafficLights />
		<span class="title">New recording</span>
		<span class="recordings">Recordings <Icon name="angle-down" size={12} class="chevron" /></span>
		<Icon name="cog" size={16} class="settings" />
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
			<!-- Normal builds hide Device; native `FEATURES=ios-capture` restores it. -->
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
		<div class="shortcuts"><Icon name="angle-right" size={12} class="chevron" />Keyboard shortcuts</div>
		{#if !chosen}
			<h4>Desktop</h4>
			{@render toggle('Hide desktop icons', false)}
			{@render toggle('Hide Dock', false)}
		{/if}
	</aside>

	<div class="controls">
		{#each ['Microphone', 'System'] as label, i (label)}
			<div class="meter">
				{label}
				<span class="level"><span style:width="{meter(i * 2.1) * 100}%"></span></span>
			</div>
		{/each}
		<span class="clock">
			3 s
			<Icon name="stopwatch" size={16} />
		</span>
		<span class={['record', { pressed: pressed === 'record' }]} data-target="record">
			<Icon name="circle" size={9} class="record-dot" />Record {chosen ? 'window' : 'display'}
		</span>
	</div>
</div>

<style>
	.start {
		position: absolute;
		inset: 0;
		background: var(--window);
		color: var(--text);
		font-size: var(--body-size, 13px);
	}

	.toolbar {
		position: absolute;
		inset: 0 0 auto;
		display: flex;
		align-items: center;
		gap: var(--gap-sibling, 8px);
		height: 40px;
		padding-left: 88px;
		padding-right: var(--panel-inset, 20px);
		border-bottom: 1px solid var(--separator);
	}

	.title {
		font-size: var(--body-size, 13px);
		font-weight: 600;
	}

	.recordings {
		color: var(--secondary);
		display: flex;
		align-items: center;
		gap: var(--gap-detail, 4px);
		height: var(--control-height, 30px);
		margin-left: var(--gap-sibling, 8px);
		padding: 0 8px;
		border-radius: 6px;
	}

	.toolbar :global(.settings) {
		margin-left: auto;
		box-sizing: border-box;
		width: 30px;
		height: 30px;
		padding: 7px;
		color: var(--secondary);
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
		padding: var(--panel-inset, 20px);
		overflow: hidden;
		background: var(--sidebar);
	}

	.sidebar > * { flex-shrink: 0; }

	h4 {
		margin: 0 0 var(--gap-sibling, 8px);
		font-size: var(--body-size, 13px);
		font-weight: 600;
		line-height: 16px;
	}

	h4:not(:first-child) {
		margin-top: var(--gap-subgroup, 16px);
		border-top: 1px solid var(--separator);
		padding-top: var(--gap-subgroup, 16px);
	}
	.shortcuts {
		display: flex;
		align-items: center;
		gap: var(--gap-detail, 4px);
		margin-top: var(--gap-sibling, 8px);
		line-height: 22px;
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
		font-size: var(--body-size, 13px);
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
		gap: var(--gap-sibling, 8px);
	}

	.choice + .row, .row + .row { margin-top: var(--gap-sibling, 8px); }
	.check + .check { margin-top: var(--gap-detail, 4px); }
	.row .button { flex: 1; height: var(--control-height, 30px); }
	.device { margin: var(--gap-detail, 4px) 0; }
	.size {
		display: flex;
		align-items: center;
		gap: var(--gap-sibling, 8px);
		margin-top: var(--gap-detail, 4px);
		font-size: var(--caption-size, 11px);
	}

	.combo {
		display: flex;
		flex: 1;
		align-items: center;
		justify-content: space-between;
		height: var(--control-height, 30px);
		padding: 0 8px;
		border-radius: 6px;
		background: var(--control);
		box-shadow: inset 0 0 0 0.5px var(--control-edge);
	}

	.button {
		display: grid;
		place-items: center;
		height: var(--control-height, 30px);
		padding: 0 8px;
		border-radius: 6px;
		background: var(--control);
		box-shadow: inset 0 0 0 0.5px var(--control-edge);
		white-space: nowrap;
	}

	.check {
		display: flex;
		align-items: center;
		justify-content: space-between;
		height: var(--control-height, 30px);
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
		margin-top: var(--gap-sibling, 8px);
	}

	.controls {
		position: absolute;
		left: 214px;
		bottom: var(--gap-subgroup, 16px);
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
		gap: var(--gap-detail, 4px);
		width: 140px;
		height: 32px;
		border-radius: 8px;
		background: var(--text);
		color: var(--window);
		font-weight: 600;
		transition: scale 0.1s;
	}

	.record :global(.record-dot) {
		color: #ff3b30;
	}

	.record.pressed {
		scale: 0.9;
	}

	.clock {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: var(--gap-detail, 4px);
		padding: 0 8px;
		width: 64px;
		height: 32px;
		margin: 0 var(--gap-subgroup, 16px) 0 12px;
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
		margin-right: var(--gap-sibling, 8px);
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
