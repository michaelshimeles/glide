<script lang="ts">
	import Icon from './Icon.svelte';
	import Segmented from './Segmented.svelte';

	type Props = {
		progress?: number | null;
		done?: boolean;
		pressed?: boolean;
		seconds?: number;
		estimate?: number;
		size?: number;
		speed?: number;
		format?: 'MP4' | 'GIF';
		codec?: 'H.264' | 'HEVC' | 'ProRes';
		fit?: boolean;
		target?: number;
		warning?: string | null;
		codecError?: string | null;
		error?: string | null;
	};

	/** The editor's Export window: settings, progress, result, or failure. */
	let {
		progress = null,
		done = false,
		pressed = false,
		seconds = 3.3,
		estimate = 2,
		size = 1.7,
		speed = 3.9,
		format = 'MP4',
		codec = 'H.264',
		fit = false,
		target = 10,
		warning = null,
		codecError = null,
		error = null
	}: Props = $props();

	let running = $derived(progress !== null && !done);
	let resolution = $derived(format === 'GIF' ? '480p' : '1080p');
	let frameRate = $derived(format === 'GIF' ? '15 fps' : '60 fps');
	let quality = $derived(format === 'GIF' ? 'Studio' : 'Social media');
</script>

{#snippet menu(value: string, numeric = false)}
	<span class={['menu', { numeric }]}>
		{value}
		{#if !numeric}<Icon name="angle-down" size={12} class="chevron" />{/if}
	</span>
{/snippet}

{#snippet toggle(label: string, on: boolean)}
	<div class="toggle-row">
		<span>{label}</span>
		<span class={['toggle', { on }]}><span></span></span>
	</div>
{/snippet}

{#snippet summary()}
	<div class="summary">
		<span class="estimate">1604×1080 • {seconds.toFixed(1)} s • about {estimate} MB</span>
		{#if warning}
			<div class="note">
				<Icon name="triangle-exclamation" size={16} />
				<span>{warning}</span>
			</div>
		{/if}
	</div>
{/snippet}

<div class="sheet">
	<div class="head">
		<span class="title">Export</span>
		<span class="format">{format}</span>
		<span class="close">Close</span>
	</div>
	<div class="body">
		{#if running}
			{@const p = progress ?? 0}
			{@render summary()}
			<div class="progress-head">
				<span>Exporting {format}</span>
				<span class="caption">{Math.round(p * 100)}%</span>
			</div>
			<div class="progress-track"><span class="progress-fill" style:width="{p * 100}%"></span></div>
			<p class="caption">
				{p > 0.02 ? `About ${Math.max(1, Math.ceil(((1 - p) * seconds) / speed))} s left` : 'Preparing the encoder…'}
			</p>
		{:else if done}
			<div class="summary">
				<div class="result-title">
					<Icon name="checkmark" size={16} class="success" />
					<span>Export complete</span>
				</div>
				<span class="caption">Product tour.mp4</span>
				<span class="caption">1604×1080 • {size.toFixed(1)} MB • {speed.toFixed(1)}× real time</span>
			</div>
			<div class="result-actions">
				<span class="button">Show in Finder</span>
				<span class="button">Copy</span>
				<span class="button">Open</span>
			</div>
		{:else if error}
			<div class="summary">
				<div class="result-title">
					<Icon name="triangle-exclamation" size={16} class="error" />
					<span>Export failed</span>
				</div>
				<span class="error-text">{error}</span>
			</div>
		{:else}
			<div class="pair">
				<div class="field">
					<span class="field-label">Format</span>
					<Segmented items={['GIF', 'MP4']} selected={format === 'GIF' ? 0 : 1} stretch />
				</div>
				<div class="field">
					<span class="field-label">Resolution</span>
					{@render menu(resolution)}
				</div>
			</div>
			<div class="pair">
				<div class="field">
					<span class="field-label">Frame rate</span>
					{@render menu(frameRate)}
				</div>
				<div class="field">
					<span class="field-label">Quality</span>
					{@render menu(quality)}
				</div>
			</div>
			{#if format === 'MP4'}
				<div class={['field', { 'has-error': codecError }]}>
					<span class="field-label">Codec</span>
					<Segmented items={['H.264', 'HEVC', 'ProRes']} selected={['H.264', 'HEVC', 'ProRes'].indexOf(codec)} stretch />
					{#if codecError}<span class="validation">{codecError}</span>{/if}
				</div>
				{#if codec !== 'ProRes'}
					<div class="divider"></div>
					{@render toggle('Fit to file size', fit)}
					{#if fit}
						<div class="field">
							<span class="field-label">Target size</span>
							{@render menu(`${target} MB`, true)}
						</div>
					{/if}
				{/if}
			{:else}
				<div class="divider"></div>
				{@render toggle('Loop GIF', true)}
			{/if}
			{@render summary()}
		{/if}
		<div class={['footer', { running }]}>
			{#if running}
				<span class="button">Cancel</span>
			{:else}
				<span class="button">{done || error ? 'Close' : 'Cancel'}</span>
				<span
					class={['primary', { pressed, disabled: Boolean(codecError) }]}
					aria-disabled={codecError ? 'true' : undefined}
					data-target={done || error || codecError ? undefined : 'go'}
				>{done ? 'Export again' : error ? 'Retry' : `Export ${format}`}</span>
			{/if}
		</div>
	</div>
</div>

<style>
	.sheet {
		width: 420px;
		overflow: hidden;
		border-radius: 14px;
		background: var(--popover);
		box-shadow:
			0 0 0 1px var(--control-edge),
			0 16px 48px var(--drop);
		color: var(--text);
		font-size: var(--body-size, 13px);
	}

	.head {
		display: flex;
		align-items: center;
		height: 46px;
		padding: 8px 16px 8px 20px;
	}

	.title {
		font-size: 17px;
		font-weight: 600;
	}

	.format {
		margin-left: auto;
		margin-right: 8px;
		color: var(--secondary);
		font-size: var(--caption-size, 11px);
		line-height: 16px;
	}

	.close {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		height: var(--control-height, 30px);
		padding: 0 8px;
		border-radius: 6px;
		color: var(--secondary);
		font-size: var(--body-size, 13px);
	}

	.body {
		display: flex;
		flex-direction: column;
		gap: var(--gap-subgroup, 16px);
		padding: var(--gap-subgroup, 16px) var(--panel-inset, 20px) var(--panel-inset, 20px);
	}

	.pair {
		display: grid;
		grid-template-columns: repeat(2, minmax(0, 1fr));
		gap: var(--gap-subgroup, 16px);
	}

	.field {
		display: flex;
		flex-direction: column;
		gap: var(--gap-detail, 4px);
		height: 50px;
	}

	.field.has-error {
		height: 70px;
	}

	.validation {
		color: var(--record);
		font-size: var(--caption-size, 11px);
		line-height: 16px;
	}

	.field-label {
		color: var(--secondary);
		font-size: var(--caption-size, 11px);
		line-height: 16px;
	}

	.field :global(.segmented),
	.menu {
		width: 100%;
	}

	.menu {
		display: flex;
		align-items: center;
		justify-content: space-between;
		height: var(--control-height, 30px);
		padding: 0 8px;
		border-radius: 6px;
		background: var(--control);
		box-shadow: inset 0 0 0 0.5px var(--control-edge);
		font-size: var(--body-size, 13px);
	}

	.menu.numeric {
		justify-content: center;
	}

	.divider {
		height: 1px;
		background: var(--separator);
	}

	.toggle-row {
		display: flex;
		align-items: center;
		justify-content: space-between;
		height: var(--control-height, 30px);
	}

	.toggle {
		position: relative;
		width: 34px;
		height: 20px;
		border-radius: 10px;
		background: var(--separator);
	}

	.toggle span {
		position: absolute;
		top: 2px;
		left: 2px;
		width: 16px;
		height: 16px;
		border-radius: 50%;
		background: #fff;
		box-shadow: 0 1px 2px rgba(0, 0, 0, 0.3);
	}

	.toggle.on {
		background: var(--accent);
		box-shadow: inset 0 0 0 1px var(--accent-line);
	}

	.toggle.on span {
		transform: translateX(14px);
		background: var(--on-accent);
	}

	.summary {
		display: flex;
		flex-direction: column;
		gap: var(--gap-detail, 4px);
		padding: var(--gap-subgroup, 16px);
		border-radius: 8px;
		background: var(--field);
	}

	.estimate {
		line-height: 18px;
	}

	.caption,
	.error-text {
		margin: 0;
		color: var(--secondary);
		font-size: var(--caption-size, 11px);
		line-height: 16px;
	}

	.note,
	.result-title {
		display: flex;
		align-items: center;
		gap: var(--gap-sibling, 8px);
	}

	.note {
		align-items: flex-start;
		color: var(--accent-line);
		font-size: var(--caption-size, 11px);
		line-height: 16px;
	}

	.note span {
		color: var(--text);
	}

	.result-title {
		font-weight: 600;
	}

	.result-title :global(.success) {
		color: var(--done);
	}

	.result-title :global(.error) {
		color: #ff453a;
	}

	.error-text {
		color: var(--text);
	}

	.progress-head {
		display: flex;
		align-items: center;
		justify-content: space-between;
		font-weight: 600;
	}

	.progress-track {
		height: 8px;
		overflow: hidden;
		border-radius: 4px;
		background: var(--field);
	}

	.progress-fill {
		display: block;
		height: 100%;
		border-radius: 4px;
		background: var(--accent-line);
	}

	.result-actions {
		display: grid;
		grid-template-columns: repeat(3, minmax(0, 1fr));
		gap: var(--gap-sibling, 8px);
	}

	.button,
	.primary {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		box-sizing: border-box;
		min-width: 96px;
		height: var(--control-height, 30px);
		padding: 0 12px;
		border-radius: 6px;
		background: var(--control);
		box-shadow: inset 0 0 0 0.5px var(--control-edge);
		font-size: var(--body-size, 13px);
		white-space: nowrap;
	}

	.result-actions .button {
		min-width: 0;
		width: 100%;
		padding: 0 8px;
	}

	.primary {
		min-width: 128px;
		background: var(--accent);
		box-shadow: inset 0 0 0 1px var(--accent-line);
		color: var(--on-accent);
		font-weight: 600;
		transition: filter 0.1s;
	}

	.primary.pressed {
		filter: brightness(0.82);
	}

	.primary.disabled {
		opacity: 0.45;
	}

	.footer {
		display: flex;
		align-items: center;
		justify-content: space-between;
		padding-top: var(--gap-subgroup, 16px);
		border-top: 1px solid var(--separator);
	}

	.footer.running {
		justify-content: flex-end;
	}
</style>
