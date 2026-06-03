import { UUID } from "crypto";

export type MenuItem = {
    newMenu: { menuKey: string, name: string, },
    action: { liftName: string, liftTypeId: UUID },
};

export type LiftSet = {
    reps: number,
    weightLb?: number,
};

export type LiftUIInfo = {
    exerciseId: UUID,
    name: string,
    sets: | {weighted?: LiftSet[]; unWeighted?: LiftSet[]},
    active: boolean,
};

export type LiftUIInfoInput = {
    // name: string,
    // sets: | {weighted?: LiftSet[]; unWeighted?: LiftSet[]},
    // active: boolean,
    liftTypeId: UUID,
};