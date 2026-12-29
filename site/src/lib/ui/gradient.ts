/** Canvas presets in the same order as project/model.rs. */
export const GRADIENTS = {
	lavender: { name: 'Lavender', from: '#b698f6', to: '#95c5ea' },
	candy: { name: 'Cotton candy', from: '#c8ddf4', middle: '#f5ccd4', to: '#b9a5ca' },
	sunset: { name: 'Sunset', from: '#f7ba2b', to: '#ea5358' },
	peach: { name: 'Peach', from: '#ffcba8', to: '#f86392' },
	slate: { name: 'Slate', from: '#848d94', to: '#61696b' },
	lime: { name: 'Lime', from: '#fafa00', to: '#70970c' },
	citrus: { name: 'Citrus', from: '#ff930f', to: '#fffa5c' }
} as const;

export type GradientId = keyof typeof GRADIENTS;
export const GRADIENT_IDS = Object.keys(GRADIENTS) as GradientId[];

/** Native gradient angles use the CSS convention: 0° points up, 90° right. */
export const gradientCss = (id: GradientId) => {
	const gradient = GRADIENTS[id];
	const middle = 'middle' in gradient ? `${gradient.middle} 50%, ` : '';
	return `linear-gradient(90deg, ${gradient.from}, ${middle}${gradient.to})`;
};
