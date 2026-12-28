<script lang="ts">
	import Canvas from '#lib/ui/Canvas.svelte';
	import ExportSheet from '#lib/ui/ExportSheet.svelte';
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
		sheet: { shown: number; progress: number | null; done: boolean };
	};

	/** Glide's editor (`editor.rs`) playing back the recording from the first chapter. */
	let { r, playing, tab, smoothing, wallpaper, padding, roundness, zooms, pressed, sheet }: Props = $props();

	let raw = $derived(smoothing === 'Off');
	let camera = $derived(REC.camera(r));
</script>

<div class="editor">
	<div class="toolbar">
		<TrafficLights />
		<svg class="back" viewBox="0 0 16 16" aria-hidden="true"><path d="M11 2 5 8l6 6" /></svg>
		<span class="title">Product tour</span>
		<span class="divider"></span>
		<span class="icons">
			<svg viewBox="0 0 16 16"><path d="M6 4.5 3 7.5l3 3M3.5 7.5h6a3 3 0 0 1 0 6H8" /></svg>
			<svg viewBox="0 0 16 16"><path d="M10 4.5l3 3-3 3M12.5 7.5h-6a3 3 0 0 0 0 6H8" /></svg>
		</span>
		<span class="button">Presets <svg viewBox="0 0 8 5"><path d="M.8.8 4 4 7.2.8" /></svg></span>
		<span class="spacer"></span>
		<span class="button record"><i></i>Record Window <span><svg viewBox="0 0 8 5"><path d="M.8.8 4 4 7.2.8" /></svg></span></span>
		<span class="divider"></span>
		<span class="button recordings">Recordings <svg viewBox="0 0 8 5"><path d="M.8.8 4 4 7.2.8" /></svg></span>
		<svg class="settings" viewBox="0 0 20 20" aria-hidden="true">
			<circle cx="10" cy="10" r="2.5" />
			<circle cx="10" cy="10" r="6.5" />
			<path d="M10 1v3m0 12v3M1 10h3m12 0h3M3.6 3.6l2 2m8.8 8.8 2 2M3.6 16.4l2-2m8.8-8.8 2-2" />
		</svg>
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
			style:left="{EDITOR.sheet.x}px"
			style:top="{EDITOR.sheet.y}px"
			style:opacity={sheet.shown}
			style:transform="scale({0.96 + 0.04 * sheet.shown})"
		>
			<ExportSheet
				progress={sheet.progress}
				done={sheet.done}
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
		font-size: 13px;
	}

	.toolbar {
		position: absolute;
		inset: 0 0 auto;
		display: flex;
		align-items: center;
		gap: 4px;
		height: 40px;
		padding: 0 20px 0 88px;
		border-bottom: 1px solid var(--separator);
	}

	.button,
	.primary {
		display: flex;
		align-items: center;
		gap: 6px;
		height: 30px;
		padding: 0 9px;
		border-radius: 6px;
		white-space: nowrap;
	}

	.title {
		font-weight: 600;
	}

	.recordings {
		margin-left: 4px;
		margin-right: 4px;
	}

	svg {
		width: 8px;
		height: 5px;
		fill: none;
		stroke: var(--text);
		stroke-width: 1.4;
	}

	.spacer {
		flex: 1;
	}

	.back, .settings {
		width: 30px;
		height: 18px;
		stroke-width: 1.7;
		stroke-linejoin: round;
	}

	.divider {
		width: 1px;
		height: 18px;
		margin: 0 11.5px;
		background: var(--separator);
	}

	.record {
		background: var(--control);
		padding-right: 0;
	}

	.record span {
		display: grid;
		place-items: center;
		width: 30px;
		height: 100%;
		border-left: 1px solid var(--window);
	}

	.record i {
		width: 8px;
		height: 8px;
		border-radius: 50%;
		background: var(--record);
	}

	.icons {
		display: flex;
		gap: 4px;
		margin-right: 4px;
	}

	.icons svg {
		width: 30px;
		height: 16px;
		stroke: var(--tertiary);
		stroke-width: 1.5;
		stroke-linecap: round;
		stroke-linejoin: round;
	}

	.primary {
		margin-left: 8px;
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
		transform-origin: 50% 0;
	}
</style>
