import { UUID } from "crypto";

export type LiftSet = {
    reps: number,
    weightLb?: number,
};

export type LiftInfo = {
    exerciseId: UUID,
    name: string,
    sets: | {weighted?: LiftSet[]; unWeighted?: LiftSet[]},
    active: boolean,
};