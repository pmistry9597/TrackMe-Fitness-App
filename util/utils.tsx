import { SessionUIInfo } from '@/types/core_types';
import { SessionTypeName } from '@/types/internal';
import DirectionsRunIcon from '@mui/icons-material/DirectionsRun';
import FitnessCenterIcon from '@mui/icons-material/FitnessCenter';
import { Theme } from "@mui/material";
import { DependencyList, useMemo } from "react";

export function useTitleToColorMap(theme: Theme) : Record<string, string> {
    return useMemo(() => {
        return {
            "Run" : theme.palette.running.main,
            "Lift" : theme.palette.lifting.main,
            "BJJ" : theme.palette.bjj.main,
            "" : "",
        }
    }, []);
}

export function useTitleToIconMap(scale: number) : Record<string, React.ReactNode> {
    return useMemo(() => {
        return {
            "Run" : <DirectionsRunIcon sx={{scale}} />,
            "Lift" : <FitnessCenterIcon sx={{scale}} />,
            "" : <></>,
        };
    }, []);
}

export function useSessionTypeName(sessionUIInfo: SessionUIInfo|null) : SessionTypeName {
    return useMemo(() => {
        if (sessionUIInfo?.sessionUiType.lift != null) {
            return "Lift";
        } else if (sessionUIInfo?.sessionUiType.run != null) {
            return "Run";
        } else {
            return "";
        }
    }, [sessionUIInfo?.sessionUiType.lift, sessionUIInfo?.sessionUiType.run])
}