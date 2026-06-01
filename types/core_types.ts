import { UUID } from "crypto";

export type MenuItem = {
    newMenu: { menuKey: string },
    action: { liftName: string },
};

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

export type LiftInfoInput = {
    name: string,
    sets: | {weighted?: LiftSet[]; unWeighted?: LiftSet[]},
    active: boolean,
};