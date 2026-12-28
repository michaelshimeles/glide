/** The six gradient presets in the native inspector, in the same order. */
export const GRADIENTS = {
	dusk: { name: 'Dusk', angle: 135, from: '#ff7850', to: '#8246dc' },
	ocean: { name: 'Ocean', angle: 120, from: '#28a0ff', to: '#14dcbe' },
	candy: { name: 'Candy', angle: 90, from: '#ff6ec4', to: '#7873f5' },
	forest: { name: 'Forest', angle: 160, from: '#1e785a', to: '#96d278' },
	night: { name: 'Night', angle: 180, from: '#141828', to: '#463c78' },
	paper: { name: 'Paper', angle: 180, from: '#f5f5f0', to: '#dcdcd7' }
} as const;

export type GradientId = keyof typeof GRADIENTS;
export const GRADIENT_IDS = Object.keys(GRADIENTS) as GradientId[];

/** Native gradient angles use the CSS convention: 0° points up, 90° right. */
export const gradientCss = (id: GradientId) => {
	const gradient = GRADIENTS[id];
	return `linear-gradient(${gradient.angle}deg, ${gradient.from}, ${gradient.to})`;
};
