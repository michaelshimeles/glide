<script lang="ts" module>
	export type Segment = { start: number; end: number; label: string; selected?: boolean; shown?: number };

	/** Glide's `fmt_time`: minutes, seconds and tenths. */
	export const time = (ms: number) => {
		const s = Math.max(0, ms) / 1000;
		return `${Math.floor(s / 60)}:${(s % 60).toFixed(1).padStart(4, '0')}`;
	};
</script>

<script lang="ts">
	import { clamp } from '#lib/ease.js';
	import Icon from './Icon.svelte';

	type Props = {
		duration: number;
		/** Width of the tracks in pixels. */
		width: number;
		playhead: number;
		playing?: boolean;
		playPressed?: boolean;
		step: number;
		clips?: Segment[];
		zooms?: Segment[];
		masks?: Segment[];
		voiceovers?: { start: number; end: number }[];
		/** Collapses the add commands into an Add menu, for narrow timelines. */
		compact?: boolean;
		camera?: boolean;
		looping?: boolean;
		loopPressed?: boolean;
		disabled?: boolean;
	};

	let {
		duration,
		width,
		playhead,
		playing = false,
		playPressed = false,
		step,
		clips = [{ start: 0, end: duration, label: 'Clip' }],
		zooms = [],
		masks = [],
		voiceovers = [],
		compact = false,
		camera = false,
		looping = false,
		loopPressed = false,
		disabled = false
	}: Props = $props();

	const x = (ms: number) => (clamp(ms, 0, duration) / duration) * width;
	let ticks = $derived(Array.from({ length: Math.floor(duration / step) + 1 }, (_, i) => i * step));
	let rows = $derived([
		{ name: 'Clips', segments: clips, kind: 'clip' },
		{ name: 'Zoom', segments: zooms, kind: 'zoom' },
		{ name: 'Masks', segments: masks, kind: 'mask' }
	]);
</script>

{#snippet additions()}
	<span class="button" data-target="zoom" title="Add a zoom effect at the playhead (Z)">
		<Icon name="zoom-in" size={16} />Add zoom effect
	</span>
	<span class="button" data-target="mask" title="Blur, pixelate or highlight a region (M)">
		<Icon name="eye-slash" size={16} />Add mask
	</span>
	{#if camera}
		<span class="button" data-target="camera" title="Add a camera layout at the playhead">
			<Icon name="video-camera" size={16} />Add camera layout
		</span>
	{/if}
{/snippet}

<div class="timeline" style:width="{width}px">
	<div class="toolbar">
		<div class="edits">
			<span class="button play" class:pressed={playPressed} data-target="play">
				<Icon name={playing ? 'pause' : 'play'} size={16} />{playing ? 'Pause' : 'Play'}
			</span>
			<span class="button" data-target="split" title="Split at playhead (S)">
				<Icon name="scissors" size={16} />Split
			</span>
			{#if compact}
				<details class="add-menu">
					<summary class="button add" title="Add a timeline effect">
						Add <Icon name="angle-down" size={12} class="chevron" />
					</summary>
					<div class="menu">
						{@render additions()}
					</div>
				</details>
			{:else}
				{@render additions()}
			{/if}
		</div>
		<div class="zoom-controls">
			<button
				type="button"
				class={['button', 'icon', 'loop-control', { on: looping, pressed: loopPressed }]}
				data-target="loop"
				title={disabled ? 'Record a clip to enable looping' : 'Loop playback (L)'}
				aria-label="Loop playback"
				aria-pressed={looping}
				{disabled}
			>
				<Icon name={looping ? 'checkmark' : 'arrows-rotate-clockwise'} size={16} />
			</button>
			<span class="zoom-pair">
				<span class="button icon" data-target="zoom-out" title="Zoom out the timeline view" aria-label="Zoom out timeline view">
					<Icon name="zoom-out" size={16} />
				</span>
				<span class="button icon" data-target="zoom-in" title="Zoom in the timeline view" aria-label="Zoom in timeline view">
					<Icon name="zoom-in" size={16} />
				</span>
			</span>
		</div>
	</div>
	<div class="tracks">
		{#each ticks as tick (tick)}
			<span class="tick" style:left="{x(tick)}px"></span>
			{#if x(tick) + 40 <= width}
				<span class="tick-label" style:left="{x(tick) + 3}px">{time(tick)}</span>
			{/if}
		{/each}
		{#each rows as row, i (row.name)}
			<div class="track" style:top="{20 + i * 48}px">
				<span class="name">{row.name}</span>
				{#each row.segments as s (s.start)}
					{@const shown = s.shown ?? 1}
					{#if shown > 0}
						<span
							class={['segment', row.kind, { selected: s.selected }]}
							style:left="{x(s.start) + 1}px"
							style:width="{Math.max(0, x(s.end) - x(s.start) - 2)}px"
							style:opacity={Math.min(1, shown * 1.5)}
							style:transform="scale({0.7 + 0.3 * shown})"
						>
							{#if x(s.end) - x(s.start) > 40}{s.label}{/if}
						</span>
					{/if}
				{/each}
				{#if i === 0}
					{#each voiceovers as v (v.start)}
						<span class="voice" style:left="{x(v.start) + 2}px" style:width="{x(v.end) - x(v.start) - 4}px"></span>
					{/each}
				{/if}
			</div>
		{/each}
		<span class="playhead" style:left="{x(playhead)}px">
			<Icon name="angle-down" size={12} class="playhead-cap" />
		</span>
	</div>
</div>

<style>
	.timeline {
		display: flex;
		flex-direction: column;
		gap: var(--gap-sibling, 8px);
		color: var(--text);
	}

	.toolbar,
	.edits,
	.zoom-controls,
	.zoom-pair {
		display: flex;
		align-items: center;
	}

	.toolbar {
		gap: var(--gap-sibling, 8px);
		height: var(--control-height, 30px);
		font-size: var(--body-size, 13px);
	}

	.play {
		width: 80px;
		justify-content: center;
	}

	.play.pressed { background: var(--separator); }

	.edits {
		flex-shrink: 0;
		gap: var(--gap-sibling, 8px);
	}

	.button {
		display: flex;
		flex-shrink: 0;
		align-items: center;
		gap: var(--gap-detail, 4px);
		height: var(--control-height, 30px);
		padding: 0 8px;
		border-radius: 6px;
		color: var(--secondary);
		white-space: nowrap;
	}

	.button.icon {
		flex: 0 0 var(--control-height, 30px);
		justify-content: center;
		width: var(--control-height, 30px);
		padding: 0;
	}

	.zoom-controls {
		flex-shrink: 0;
		gap: var(--gap-subgroup, 16px);
		margin-left: auto;
	}

	.zoom-pair {
		gap: var(--gap-detail, 4px);
	}

	.loop-control {
		border: 1px solid transparent;
		background: transparent;
		font: inherit;
		cursor: pointer;
		transition:
			background-color 80ms,
			color 80ms,
			box-shadow 80ms;
	}

	.loop-control:hover {
		background: color-mix(in srgb, var(--text) 8%, transparent);
		color: var(--text);
	}

	.loop-control.on {
		background: color-mix(in srgb, var(--text) 12%, transparent);
		color: var(--text);
	}

	.loop-control.on:hover {
		background: color-mix(in srgb, var(--text) 16%, transparent);
	}

	.loop-control:active,
	.loop-control.pressed {
		background: var(--accent);
		color: var(--on-accent);
	}

	.loop-control:focus-visible {
		outline: 2px solid var(--accent-line);
		outline-offset: -2px;
	}

	.loop-control:disabled {
		color: var(--tertiary);
		cursor: default;
	}

	.add-menu {
		position: relative;
		flex-shrink: 0;
	}

	.add-menu summary {
		list-style: none;
		user-select: none;
	}

	.add-menu summary::-webkit-details-marker {
		display: none;
	}

	.add-menu[open] > .add {
		background: color-mix(in srgb, var(--text) 12%, transparent);
		color: var(--text);
	}

	.menu {
		position: absolute;
		z-index: 5;
		top: calc(100% + var(--gap-detail, 4px));
		left: 0;
		display: flex;
		flex-direction: column;
		gap: var(--gap-detail, 4px);
		box-sizing: border-box;
		width: max-content;
		min-width: 100%;
		padding: var(--gap-detail, 4px);
		border-radius: 8px;
		background: var(--popover);
		box-shadow: 0 8px 24px var(--drop), 0 0 0 1px var(--control-edge);
	}

	.tracks {
		position: relative;
		height: 166px;
	}

	.tick {
		position: absolute;
		top: 13px;
		width: 1px;
		height: 5px;
		background: var(--tertiary);
	}

	.tick-label {
		position: absolute;
		top: 1px;
		color: var(--secondary);
		font-size: var(--caption-size, 11px);
		line-height: 12px;
		white-space: nowrap;
	}

	.track {
		position: absolute;
		left: 0;
		right: 0;
		height: 40px;
		border-radius: 6px;
		background: var(--track);
	}

	.name {
		position: absolute;
		top: 13px;
		right: 8px;
		color: var(--tertiary);
		font-size: var(--caption-size, 11px);
		line-height: 13px;
	}

	.segment {
		position: absolute;
		top: 0;
		bottom: 0;
		display: flex;
		align-items: center;
		overflow: hidden;
		padding-left: 8px;
		border-radius: 6px;
		color: #fff;
		font-size: var(--caption-size, 11px);
		font-weight: 600;
		white-space: nowrap;
		transform-origin: 0 50%;
	}

	.clip {
		background: var(--clip);
	}

	.zoom {
		background: var(--zoom);
	}

	.mask {
		background: var(--mask);
	}

	.selected {
		box-shadow: inset 0 0 0 2px #fff;
	}

	.clip.selected {
		background: var(--clip-on);
	}

	.voice {
		position: absolute;
		bottom: 3px;
		height: 4px;
		border-radius: 2px;
		background: var(--accent);
		box-shadow: 0 0 0 1px var(--on-accent);
	}

	.playhead {
		position: absolute;
		top: 16px;
		bottom: 0;
		width: 2px;
		margin-left: -1px;
		background: var(--accent);
		box-shadow: 0 0 0 1px var(--on-accent);
	}

	.playhead :global(.playhead-cap) {
		position: absolute;
		top: 0;
		left: -5px;
		color: var(--accent);
	}
</style>
