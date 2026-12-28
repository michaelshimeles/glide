<script lang="ts">
	import Canvas from '#lib/ui/Canvas.svelte';
	import ExportSheet from '#lib/ui/ExportSheet.svelte';
	import Icon from '#lib/ui/Icon.svelte';
	import Timeline from '#lib/ui/Timeline.svelte';
	import TrafficLights from '#lib/ui/TrafficLights.svelte';
	import type { WallpaperId } from '#lib/ui/wallpaper.js';
	import Inspector, { type Smoothing, type Tab } from './Inspector.svelte';
	import { EDITOR, REC, pressedButton } from './script.js';

	type Props = {
		r: number;
		playing: boolean;
		tab: Tab;
		smoothing: Smoothing;
		wallpaper: { id: WallpaperId; from?: WallpaperId; fade: number };
		padding: number;
		roundness: number;
		/** How far each automatic zoom has popped onto the timeline. */
		zooms: [number, number];
		pressed: string | null;
		sheet: { shown: number; progress: number | null; done: boolean; codecError?: string | null };
	};

	/** Glide's editor (`editor.rs`) playing back the recording from the first chapter. */
	let { r, playing, tab, smoothing, wallpaper, padding, roundness, zooms, pressed, sheet }: Props = $props();

	let raw = $derived(smoothing === 'Off');
	let camera = $derived(REC.camera(r));
</script>

<div class="editor">
	<div class="toolbar">
		<TrafficLights />
		<Icon name="angle-left" size={16} class="back" />
		<span class="title">Product tour</span>
		<span class="icons">
			<Icon name="arrow-u-left-up" size={16} />
			<Icon name="arrow-u-right-up" size={16} />
		</span>
		<span class="button">Presets <Icon name="angle-down" size={12} class="chevron" /></span>
		<span class="spacer"></span>
		<span class="record-group">
			<span class="record-main"><Icon name="circle" size={8} class="record-dot" />Record Window</span>
			<span class="record-menu"><Icon name="angle-down" size={12} class="chevron" /></span>
		</span>
		<span class="button recordings">Recordings <Icon name="angle-down" size={12} class="chevron" /></span>
		<Icon name="cog" size={16} class="settings" />
		<span class={['primary', { pressed: pressed === 'export' }]} data-target="export">Export</span>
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
			wallpaper={wallpaper.id}
			from={wallpaper.from}
			fade={wallpaper.fade}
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

	<Inspector {tab} {smoothing} wallpaper={wallpaper.id} {padding} {roundness} {pressed} />

	<div class="timeline">
		<Timeline
			duration={REC.duration}
			width={EDITOR.timeline.w}
			playhead={r}
			step={500}
			{playing}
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

	.title {
		font-size: var(--body-size, 13px);
		font-weight: 600;
	}

	.recordings {
		margin-left: calc(var(--gap-section, 24px) - var(--gap-detail, 4px));
		margin-right: var(--gap-detail, 4px);
	}

	.spacer {
		flex: 1;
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
		border-radius: 7px;
		background: var(--control);
		box-shadow: inset 0 0 0 0.5px var(--control-edge);
	}

	.record-main {
		display: flex;
		align-items: center;
		gap: var(--gap-sibling, 8px);
		padding: 0 10px 0 6px;
		color: var(--text);
		font-weight: 600;
		white-space: nowrap;
	}

	.record-menu {
		display: grid;
		place-items: center;
		width: 30px;
		height: 30px;
		color: var(--secondary);
	}

	.record-group :global(.record-dot) {
		color: var(--record);
	}

	.icons {
		display: flex;
		gap: var(--gap-detail, 4px);
		margin-left: calc(var(--gap-section, 24px) - var(--gap-detail, 4px));
		margin-right: var(--gap-detail, 4px);
		color: var(--secondary);
	}

	.icons :global(svg) {
		box-sizing: border-box;
		width: 30px;
		height: 30px;
		padding: 7px;
	}

	.primary {
		margin-left: var(--gap-detail, 4px);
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

	.timeline {
		position: absolute;
		left: 0;
		bottom: 0;
		width: 948px;
		height: 236px;
		padding: 8px 12px;
		border-top: 1px solid var(--separator);
		background: var(--sidebar);
	}

	.sheet {
		position: absolute;
		transform-origin: 50% 50%;
	}
</style>
