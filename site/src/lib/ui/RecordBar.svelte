<script lang="ts">
	import Icon from './Icon.svelte';

	/** The floating recording control bar (`recbar.rs`): 286×44 points, laid out at the app's offsets. */
	let {
		countdown = 0,
		elapsed = 0,
		pressed = false
	}: { countdown?: number; elapsed?: number; pressed?: boolean } = $props();

	let clock = $derived(`00:${String(Math.floor(elapsed / 1000)).padStart(2, '0')}`);
	/** The dot pulses about once a second while recording. */
	let pulse = $derived(countdown > 0 ? 1 : 0.65 + 0.35 * Math.cos((elapsed / 850) * Math.PI));
</script>

<div class="bar">
	<span class={['dot', { waiting: countdown > 0 }]} style:opacity={pulse}>
		<Icon name="circle" size={10} />
	</span>
	<span class={['timer', { waiting: countdown > 0 }]}>{countdown > 0 ? `Starts in ${countdown}` : clock}</span>
	<span class="icon cancel" style:left="128px">
		<Icon name="x" size={16} />
	</span>
	<span class="icon restart" style:left="162px">
		<Icon name="arrow-rotate-left" size={16} />
	</span>
	<span class="icon pause" style:left="196px">
		<Icon name="pause" size={16} />
	</span>
	<span class={['stop', { pressed, waiting: countdown > 0 }]}>
		<Icon name="stop" size={16} />
	</span>
</div>

<style>
	.bar {
		position: relative;
		width: 286px;
		height: 44px;
		border-radius: 22px;
		background: rgba(30, 30, 32, 0.78);
		backdrop-filter: blur(20px) saturate(160%);
		box-shadow:
			inset 0 0 0 1px rgba(255, 255, 255, 0.14),
			0 12px 32px rgba(0, 0, 0, 0.45);
		color: #fff;
	}

	.bar > * {
		position: absolute;
	}

	.dot {
		top: 17px;
		left: 18px;
		display: grid;
		place-items: center;
		width: 10px;
		height: 10px;
		color: #ff453a;
	}

	.dot.waiting {
		color: #8e8e93;
	}

	.timer {
		top: 0;
		left: 36px;
		font: 600 15px/44px var(--ui);
		font-variant-numeric: tabular-nums;
		white-space: nowrap;
	}

	.timer.waiting {
		font-size: 13px;
	}

	.icon {
		top: 7px;
		display: grid;
		place-items: center;
		width: 30px;
		height: 30px;
		color: rgba(255, 255, 255, 0.92);
	}

	.waiting ~ .icon {
		opacity: 0.4;
	}

	.stop {
		top: 7px;
		left: 244px;
		display: grid;
		place-items: center;
		width: 30px;
		height: 30px;
		border-radius: 50%;
		background: #ff453a;
		color: #fff;
		transition: scale 0.1s;
	}

	.stop.waiting {
		opacity: 0.45;
	}

	.stop.pressed {
		scale: 0.88;
	}
</style>
