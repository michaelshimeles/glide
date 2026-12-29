<script lang="ts">
	import Icon from './Icon.svelte';
	import { time } from './Timeline.svelte';

	type Props = {
		/** Elapsed playback time in milliseconds. */
		currentTime: number;
		/** Total playback time in milliseconds. */
		duration: number;
		playing?: boolean;
		pressed?: boolean;
		disabled?: boolean;
	};

	let { currentTime, duration, playing = false, pressed = false, disabled = false }: Props = $props();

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

	.play {
		grid-column: 2;
		grid-row: 1;
		display: grid;
		place-items: center;
		box-sizing: border-box;
		width: var(--play-size, 40px);
		height: var(--play-size, 40px);
		padding: 0;
		border: 1px solid transparent;
		border-radius: 50%;
		background: var(--text);
		color: var(--sidebar);
		font: inherit;
		cursor: pointer;
		transition:
			background-color 80ms,
			color 80ms,
			box-shadow 80ms;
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
</style>
