import { UUID } from "crypto";

export const NIL_UUID: UUID = "00000000-0000-0000-0000-000000000000";

// These types should closely match those found in ui_structs.rs

export type LoadedState = "Starting"|"Login"|"Ready"; // Okay this isn't actually stored in ui_structs.rs

export type DashUiInfo = {
    runCount: number,
    liftCount: number,
    
    runsPerWeekDay: number[],
    liftsPerWeekDay: number[],

    exerciseDays: number,
    restingDays: number,
};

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
    liftTypeId: UUID,
};

export type LiftTrendUIInfo = {
    name: string,
};

export type LiftInstanceInfo = {
    content: {liftSets: LiftSet[],
    weighted: boolean,
    sessionDatetime: string,}|null,

    hasPrev: boolean,
    hasNext: boolean,
};

export type LiftChartInfo = {
    xData: string[],
    repsData: number[],
    weightData: number[]|null,

    minRfc3339: string,
    maxRfc3339: string,
};

export type DurationUpdate = {
    startRfc3339?: string | null,
    // endRfc3339?: string | null,
    endOrElapsed?: {
        endRfc3339?: string,
        elapsedMins?: number,
    },
};

export type SessionUIInfo = {
    sessionId: UUID,
    notes: string,
    
    start: string,
    end: string,
    totalMins: number,
    timeDeltaMs: number,

    sessionUiType: SessionUiType,
};
export type SessionUiType =  {
    lift?: {
        liftCount: number, 
        setCount: number, 
        categoryNames: string[], 
        liftInfoIds: UUID[], 
    },
    run?: {
        distance: number|null,
    },
};

export type LiftUIInfoInput = {
    liftTypeId: UUID,
};

export type SessionCalendarEvent = {
    title: string;
    start: Date;
    end: Date;
    allDay?: boolean;
    sessionId: UUID,

    sessionEventType: SessionEventInfo;
};
export type SessionEventInfo = {
    lift?: {
        // sessionId: UUID,
        liftCount: number,
        setCount: number,
        categoryNames: string[],
    },
    run?: { 
        distance: number,
    },
};

export type CalendarReviewInfo = {
    runDistance: number,
    runSessions: number,

    totalLifts: number,
    liftSessions: number,
};