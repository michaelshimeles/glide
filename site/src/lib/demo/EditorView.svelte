<script lang="ts">
	import Canvas from '#lib/ui/Canvas.svelte';
	import ExportSheet from '#lib/ui/ExportSheet.svelte';
	import Icon from '#lib/ui/Icon.svelte';
	import Playback from '#lib/ui/Playback.svelte';
	import RecordingOptions from '#lib/ui/RecordingOptions.svelte';
	import Timeline from '#lib/ui/Timeline.svelte';
	import TrafficLights from '#lib/ui/TrafficLights.svelte';
	import type { GradientId } from '#lib/ui/gradient.js';
	import Inspector, { type Smoothing, type Tab } from './Inspector.svelte';
	import { EDITOR, REC, pressedButton } from './script.js';

	type Props = {
		r: number;
		playing: boolean;
		tab: Tab;
		smoothing: Smoothing;
		gradient: { id: GradientId; from?: GradientId; fade: number };
		padding: number;
		roundness: number;
		/** How far each automatic zoom has popped onto the timeline. */
		zooms: [number, number];
		pressed: string | null;
		recordOptions?: boolean;
		sheet: { shown: number; progress: number | null; done: boolean; codecError?: string | null };
	};

	/** Glide's editor (`editor.rs`) playing back the recording from the first chapter. */
	let { r, playing, tab, smoothing, gradient, padding, roundness, zooms, pressed, recordOptions = false, sheet }: Props = $props();

	let raw = $derived(smoothing === 'Off');
	let camera = $derived(REC.camera(r));
</script>

<div class="editor">
	<div class="toolbar">
		<TrafficLights />
		<div class="leading">
			<Icon name="angle-left" size={16} class="back" />
			<span class="title">Product tour</span>
			<span class="button recordings">Recordings <Icon name="angle-down" size={12} class="chevron" /></span>
		</div>
		<div class="editing">
			<span class="icons">
				<Icon name="arrow-rotate-left" size={16} />
				<Icon name="arrow-rotate-right" size={16} />
			</span>
			<span class="button">Presets <Icon name="angle-down" size={12} class="chevron" /></span>
		</div>
		<div class="trailing">
			<span class="record-wrap">
				<span class="record-group">
					<span class="record-main"><Icon name="circle" size={8} class="record-dot" />Record Window</span>
					<span class={['record-menu', { pressed: pressed === 'record-options' }]}><Icon name="angle-down" size={12} class="chevron" /></span>
				</span>
				{#if recordOptions}
					<div class="record-popover"><RecordingOptions source="Window" microphone /></div>
				{/if}
			</span>
			<Icon name="cog" size={16} class="settings" />
			<span class={['primary', { pressed: pressed === 'export' }]} data-target="export">Export</span>
		</div>
	</div>

	<div
		class="preview"
		style:left="{EDITOR.preview.x}px"
		style:top="{EDITOR.preview.y}px"
		style:width="{EDITOR.preview.w}px"
		style:height="{EDITOR.preview.h}px"
	>
		<Canvas
			width={EDITOR.canvas.w}
			height={EDITOR.canvas.h}
			gradient={gradient.id}
			from={gradient.from}
			fade={gradient.fade}
			{padding}
			{roundness}
			zoom={camera.zoom}
			level={camera.level}
			focus={camera.focus}
			blur={camera.blur}
			cursor={raw ? REC.raw(r) : REC.smooth(r)}
			cursorSize={30}
			cursorScale={REC.pressing(r) ? 0.8 : 1}
			cursorTilt={raw ? 0 : REC.tilt(r)}
			circles={REC.circles(r)}
			pressed={pressedButton(r)}
		/>
	</div>

	<div
		class="playback"
		style:left="{EDITOR.playback.x}px"
		style:top="{EDITOR.playback.y}px"
		style:width="{EDITOR.playback.w}px"
		style:height="{EDITOR.playback.h}px"
	>
		<Playback currentTime={r} duration={REC.duration} {playing} pressed={pressed === 'play'} />
	</div>

	<Inspector {tab} {smoothing} gradient={gradient.id} {padding} {roundness} {pressed} />

	<div class="timeline" style:top="{EDITOR.timeline.y}px">
		<Timeline
			duration={REC.duration}
			width={EDITOR.timeline.w}
			playhead={r}
			step={500}
			loopPressed={pressed === 'loop'}
			zooms={REC.zooms.map((z, i) => ({ start: z.start, end: z.end, label: '1.8× Auto', shown: zooms[i] }))}
		/>
	</div>

	{#if sheet.shown > 0}
		<div
			class="sheet"
			style:left="50%"
			style:top="50%"
			style:opacity={sheet.shown}
			style:transform="translate(-50%, -50%) scale({0.96 + 0.04 * sheet.shown})"
		>
			<ExportSheet
				progress={sheet.progress}
				done={sheet.done}
				codecError={sheet.codecError}
				pressed={pressed === 'go'}
				seconds={REC.duration / 1000}
				estimate={2}
				size={1.7}
				speed={3.9}
			/>
		</div>
	{/if}
</div>

<style>
	.editor {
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
		gap: var(--gap-detail, 4px);
		z-index: 30;
		height: 40px;
		padding: 0 var(--panel-inset, 20px) 0 88px;
		border-bottom: 1px solid var(--separator);
	}

	.button,
	.primary {
		display: flex;
		align-items: center;
		gap: var(--gap-detail, 4px);
		height: var(--control-height, 30px);
		padding: 0 8px;
		border-radius: 6px;
		white-space: nowrap;
	}

	.button {
		color: var(--secondary);
	}

	.leading,
	.trailing,
	.editing {
		display: flex;
		align-items: center;
	}

	.leading {
		min-width: 0;
		gap: var(--gap-detail, 4px);
	}

	.editing {
		position: absolute;
		left: 50%;
		transform: translateX(-50%);
		white-space: nowrap;
	}

	.trailing {
		gap: var(--gap-subgroup, 16px);
		margin-left: auto;
	}

	.title {
		max-width: 360px;
		overflow: hidden;
		font-size: var(--body-size, 13px);
		font-weight: 600;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.recordings {
		flex-shrink: 0;
		margin-left: calc(var(--gap-subgroup, 16px) - var(--gap-detail, 4px));
	}

	.record-wrap {
		position: relative;
		display: flex;
	}

	.toolbar :global(.back),
	.toolbar :global(.settings) {
		box-sizing: border-box;
		width: 30px;
		height: 30px;
		padding: 7px;
		color: var(--secondary);
	}

	.record-group {
		display: flex;
		align-items: center;
		gap: var(--gap-detail, 4px);
		height: var(--control-height, 30px);
		border-radius: 6px;
		background: var(--control);
		box-shadow: inset 0 0 0 1px var(--control-edge);
	}

	.record-main {
		display: flex;
		align-items: center;
		gap: var(--gap-sibling, 8px);
		padding: 0 10px 0 6px;
		color: var(--text);
		font-weight: 400;
		white-space: nowrap;
	}

	.record-menu {
		display: grid;
		place-items: center;
		width: 30px;
		height: 30px;
		border-radius: 6px;
		color: var(--secondary);
	}

	.record-menu.pressed {
		background: color-mix(in srgb, var(--text) 12%, transparent);
		color: var(--text);
	}

	.record-popover {
		position: absolute;
		z-index: 30;
		top: 38px;
		right: 0;
	}

	.record-group :global(.record-dot) {
		color: var(--record);
	}

	.icons {
		display: flex;
		gap: var(--gap-detail, 4px);
		margin-right: var(--gap-subgroup, 16px);
		color: var(--secondary);
	}

	.icons :global(svg) {
		box-sizing: border-box;
		width: 30px;
		height: 30px;
		padding: 7px;
	}

	.primary {
		width: 76px;
		justify-content: center;
		background: var(--accent);
		box-shadow: inset 0 0 0 1px var(--accent-line);
		color: var(--on-accent);
		font-weight: 600;
		transition: filter 0.1s;
	}

	.primary.pressed {
		filter: brightness(0.82);
	}

	.preview {
		position: absolute;
		display: grid;
		place-items: center;
		background: var(--stage);
	}

	.playback {
		position: absolute;
		padding: 0 12px 16px;
		background: var(--stage);
	}

	.timeline {
		position: absolute;
		left: 0;
		width: 948px;
		height: 244px;
		padding: 16px 12px 8px;
		border-top: 1px solid var(--separator);
		background: var(--sidebar);
	}

	.sheet {
		position: absolute;
		z-index: 40;
		transform-origin: 50% 50%;
	}
</style>
