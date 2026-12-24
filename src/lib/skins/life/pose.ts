export type Pose = {
	headX?: number;
	headY?: number;
	headZ?: number;
	rArmX?: number;
	rArmZ?: number;
	lArmX?: number;
	lArmZ?: number;
	rLegX?: number;
	lLegX?: number;
	rLegZ?: number;
	lLegZ?: number;
	rElbow?: number;
	rElbowZ?: number;
	lElbowZ?: number;
	face?: number;
	lElbow?: number;
	rKnee?: number;
	lKnee?: number;
	shift?: number;
	turn?: number;
	lean?: number;
	tilt?: number;
	lift?: number;
	cape?: number;
};

export type Gesture = {
	name: string;
	duration: number;
	calm?: boolean;
	dance?: boolean;
	special?: boolean;
	full?: (keyof Pose)[];
	pose: (p: number, t: number) => Pose;
};
