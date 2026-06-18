import { UUID } from "crypto";

export const NIL_UUID: string = "00000000-0000-0000-0000-000000000000";
export type MenuKey = UUID;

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

export type SessionUIInfo = {
    sessionId: UUID,
    lift_info_ids: UUID[],
    start: string,
    end: string,
};

export type LiftUIInfoInput = {
    // name: string,
    // sets: | {weighted?: LiftSet[]; unWeighted?: LiftSet[]},
    // active: boolean,
    liftTypeId: UUID,
};