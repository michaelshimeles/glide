<script lang="ts">
	import Icon from './Icon.svelte';

	type Source = 'Display' | 'Window' | 'Area' | 'Device';
	type Props = {
		source?: Source;
		systemAudio?: boolean;
		microphone?: boolean;
		camera?: boolean;
		/** Include the iPhone/iPad source available in iOS-capture builds. */
		device?: boolean;
	};

	/** The recording menu's static state for the scripted demo. */
	let {
		source = 'Display',
		systemAudio = true,
		microphone = false,
		camera = false,
		device = false
	}: Props = $props();
</script>

{#snippet sourceRow(value: Source, label: string)}
	<div class="row">
		<span>{label}</span>
		<span class="control" aria-hidden="true">
			<span class={['radio', { selected: source === value }]}>
				{#if source === value}<span class="radio-dot"></span>{/if}
			</span>
		</span>
	</div>
{/snippet}

{#snippet captureRow(label: string, checked: boolean)}
	<div class="row">
		<span>{label}</span>
		<span class="control" aria-hidden="true">
			<span class={['checkbox', { checked }]}>
				{#if checked}<Icon name="checkmark" size={12} />{/if}
			</span>
		</span>
	</div>
{/snippet}

<div class="popover">
	<div class="title">Recording options</div>
	<section>
		<div class="heading">Source</div>
		<div class="rows">
			{@render sourceRow('Display', 'Display')}
			{@render sourceRow('Window', 'Window')}
			{@render sourceRow('Area', 'Area')}
			{#if device || source === 'Device'}
				{@render sourceRow('Device', 'iPhone/iPad')}
			{/if}
		</div>
	</section>
	<div class="divider"></div>
	<section>
		<div class="heading">Capture</div>
		<div class="rows">
			{@render captureRow('System audio', systemAudio)}
			{@render captureRow('Microphone', microphone)}
			{@render captureRow('Camera', camera)}
		</div>
	</section>
	<div class="divider"></div>
	<div class="setup">Recording setup…</div>
</div>

<style>
	.popover {
		display: flex;
		flex-direction: column;
		box-sizing: border-box;
		position: relative;
		width: 280px;
		padding: var(--gap-subgroup, 16px) var(--gap-sibling, 8px);
		border: 1px solid var(--control-edge);
		border-radius: 10px;
		background: var(--popover);
		box-shadow: 0 4px 16px var(--drop);
		color: var(--text);
		font-family: var(--ui);
		font-size: var(--body-size, 13px);
		transform-origin: top right;
	}

	.title {
		flex-shrink: 0;
		margin-bottom: var(--gap-subgroup, 16px);
		font-size: var(--body-size, 13px);
		font-weight: 600;
		line-height: 18px;
	}

	.heading {
		margin-bottom: var(--gap-sibling, 8px);
		color: var(--secondary);
		font-size: var(--caption-size, 11px);
		font-weight: 600;
		line-height: 16px;
	}

	.rows {
		display: flex;
		flex-direction: column;
		gap: var(--gap-detail, 4px);
	}

	.row {
		display: flex;
		flex-shrink: 0;
		align-items: center;
		justify-content: space-between;
		width: 100%;
		height: var(--control-height, 30px);
		padding: 0 var(--gap-sibling, 8px);
		line-height: 16px;
	}

	.control {
		display: grid;
		flex: 0 0 16px;
		place-items: center;
		width: 16px;
		height: 16px;
	}

	.radio {
		display: grid;
		place-items: center;
		box-sizing: border-box;
		width: 12px;
		height: 12px;
		border: 1.5px solid var(--tertiary);
		border-radius: 50%;
	}

	.radio.selected {
		border-color: var(--accent-line);
	}

	.radio-dot {
		width: 6px;
		height: 6px;
		border-radius: 50%;
		background: var(--accent-line);
	}

	.checkbox {
		display: grid;
		place-items: center;
		box-sizing: border-box;
		width: 16px;
		height: 16px;
		border: 1.5px solid var(--tertiary);
		border-radius: 4px;
		color: var(--on-accent);
	}

	.checkbox.checked {
		border-color: var(--accent-line);
		background: var(--accent);
	}

	.divider {
		flex-shrink: 0;
		height: 1px;
		margin: var(--gap-subgroup, 16px) 0;
		background: var(--separator);
	}

	.setup {
		display: flex;
		flex-shrink: 0;
		align-items: center;
		justify-content: center;
		box-sizing: border-box;
		width: 100%;
		height: var(--control-height, 30px);
		border: 1px solid var(--control-edge);
		border-radius: 6px;
		background: var(--control);
		font-size: var(--body-size, 13px);
		line-height: 16px;
	}
</style>
