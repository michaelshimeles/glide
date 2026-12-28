<script lang="ts">
	import Icon from './Icon.svelte';
	import { time } from './Timeline.svelte';

	type Props = {
		/** Elapsed playback time in milliseconds. */
		currentTime: number;
		/** Total playback time in milliseconds. */
		duration: number;
		playing?: boolean;
		looping?: boolean;
		pressed?: boolean;
		loopPressed?: boolean;
		disabled?: boolean;
	};

	let {
		currentTime,
		duration,
		playing = false,
		looping = false,
		pressed = false,
		loopPressed = false,
		disabled = false
	}: Props = $props();

	// Reserve the longest elapsed value for this duration. Tabular digits keep
	// the content itself from moving as the elapsed value changes.
	let clockWidth = $derived(time(duration).length * 2 + 3);
</script>

<div class="playback">
	<span class="clock" style:width="{clockWidth}ch" role="group" aria-label="Elapsed {time(currentTime)}, total {time(duration)}">
		<span class="elapsed">{time(currentTime)}</span><span class="total"> / {time(duration)}</span>
	</span>
	<button
		type="button"
		class={['play', { pressed, disabled }]}
		data-target="play"
		title={disabled ? 'Record a clip to enable playback' : `${playing ? 'Pause' : 'Play'} (Space)`}
		aria-label={playing ? 'Pause' : 'Play'}
		{disabled}
	>
		<Icon name={playing ? 'pause' : 'play'} size={16} />
	</button>
	<button
		type="button"
		class={['loop', { on: looping, pressed: loopPressed, disabled }]}
		title={disabled ? 'Record a clip to enable looping' : 'Loop playback (L)'}
		aria-label="Loop playback"
		aria-pressed={looping}
		{disabled}
	>
		<Icon name={looping ? 'checkmark' : 'arrows-rotate-clockwise'} size={16} />Loop
	</button>
</div>

<style>
	.playback {
		display: grid;
		grid-template-columns: minmax(0, 1fr) var(--play-size, 40px) minmax(0, 1fr);
		align-items: center;
		width: 100%;
		height: var(--play-size, 40px);
		color: var(--text);
		font-family: var(--ui);
		font-size: var(--body-size, 13px);
	}

	.clock {
		grid-column: 1;
		grid-row: 1;
		display: flex;
		align-items: baseline;
		justify-self: end;
		justify-content: flex-end;
		margin-right: var(--gap-section, 24px);
		font-variant-numeric: tabular-nums;
		white-space: nowrap;
	}

	.elapsed {
		color: var(--text);
	}

	.total {
		color: var(--secondary);
	}

	.play,
	.loop {
		border: 1px solid transparent;
		font: inherit;
		cursor: pointer;
		transition:
			background-color 80ms,
			color 80ms,
			box-shadow 80ms;
	}

	.play {
		grid-column: 2;
		grid-row: 1;
		display: grid;
		place-items: center;
		box-sizing: border-box;
		width: var(--play-size, 40px);
		height: var(--play-size, 40px);
		padding: 0;
		border-radius: 50%;
		background: var(--text);
		color: var(--sidebar);
	}

	.play:hover {
		background: color-mix(in srgb, var(--text) 85%, transparent);
	}

	.play:active,
	.play.pressed {
		background: var(--accent);
		color: var(--on-accent);
	}

	.play:focus-visible {
		outline: 2px solid var(--accent-line);
		outline-offset: 2px;
	}

	.play:disabled {
		border-color: var(--control-edge);
		background: var(--control);
		color: var(--tertiary);
		cursor: default;
	}

	.loop {
		grid-column: 3;
		grid-row: 1;
		display: flex;
		align-items: center;
		justify-self: start;
		gap: var(--gap-detail, 4px);
		height: var(--control-height, 30px);
		margin-left: var(--gap-subgroup, 16px);
		padding: 0 8px;
		border-radius: 6px;
		background: transparent;
		color: var(--secondary);
		white-space: nowrap;
	}

	.loop:hover {
		background: color-mix(in srgb, var(--text) 8%, transparent);
		color: var(--text);
	}

	.loop.on {
		background: color-mix(in srgb, var(--text) 12%, transparent);
		color: var(--text);
	}

	.loop.on:hover {
		background: color-mix(in srgb, var(--text) 16%, transparent);
	}

	.loop:active,
	.loop.pressed {
		background: var(--accent);
		color: var(--on-accent);
	}

	.loop:focus-visible {
		outline: 2px solid var(--accent-line);
		outline-offset: -2px;
	}

	.loop:disabled {
		background: transparent;
		color: var(--tertiary);
		cursor: default;
	}
</style>
