"use client"
import { Backdrop, Box, Button, Card, Chip, Fab, Paper, Stack, Typography, useTheme } from "@mui/material";
import { MobileDateTimePicker } from '@mui/x-date-pickers/MobileDateTimePicker';
import { LocalizationProvider } from '@mui/x-date-pickers/LocalizationProvider';
import { AdapterDayjs } from '@mui/x-date-pickers/AdapterDayjs';
import QueryBuilderIcon from '@mui/icons-material/QueryBuilder';
import InfoIcon from '@mui/icons-material/Info';
import AddIcon from '@mui/icons-material/Add';
import '@fontsource/orbitron/400.css';
import '@fontsource/orbitron/700.css';
import LiftDisplay from "./lift-display/lift-display";
import { invoke } from '@tauri-apps/api/core';
import { useEffect, useMemo, useState } from "react";
import { SelectWorkout } from "./select_workout";
import { LiftUIInfo, LiftSet, SessionUIInfo, DurationUpdate } from "@/types/core_types";
import { UUID } from "crypto";
import dayjs, { Dayjs } from "dayjs";
import duration from 'dayjs/plugin/duration'; 
import relativeTime from 'dayjs/plugin/relativeTime';
import { SessionTypeName } from "@/types/internal";
import { useSessionTypeName, useTitleToColorMap, useTitleToIconMap } from "@/util/utils";
import DistanceDisplay from "./distance-display";
import NotesDisplay from "./notes-display";
import DurationPicker from "../util/duration-picker";

dayjs.extend(duration); 
dayjs.extend(relativeTime);

export type SessionComponentProps = {
    sessionId: UUID | null,
    closeButtonInfo: {
        text: string,
        onClick: () => void,
    },
    upperInfoUpdatedCallback?: () => void,
};

export default function SessionComponent(props: SessionComponentProps) {
    const theme = useTheme();
    
    const secondaryBgColor = theme.palette.appSecondary.main;

    const [backdropOpen, setBackDropOpen] = useState(false);

    const [infosUpdated, setInfosUpdated] = useState(false);
    function infoUpdatedCallback() {
        setInfosUpdated(infosUpdated => !infosUpdated);
        if (!!props.upperInfoUpdatedCallback) {
            props.upperInfoUpdatedCallback();
        }
    }

    const [workoutStartTime, setWorkoutStartTime] = useState(dayjs());
    const [workoutTotalMins, setWorkoutTotalMins] = useState(0);

    const [sessionUIInfo, setSessionUIInfo] = useState<SessionUIInfo | null>(null);
    useEffect(() => {
        async function load() {
            if (props.sessionId !== null) {
                const data: SessionUIInfo = await invoke('get_session_ui_info', { sessionId: props.sessionId })
                    .catch((err) => console.log(`Error from rust core: ${err}`)) as SessionUIInfo;
                setSessionUIInfo(data);

                if (data.start !== null) {
                    setWorkoutStartTime(dayjs(data.start));
                }
                if (data.totalMins !== null) {
                    setWorkoutTotalMins(data.totalMins);
                }
            }
        }
        load();
    }, [props.sessionId, infosUpdated])

    const sessionTypeName = useSessionTypeName(sessionUIInfo);

    const [liftInfos, setLiftInfos] = useState<LiftUIInfo[]>();
    // Pulling lifts from rust core
    useEffect(() => {
        if (sessionTypeName !== "Lift") {
            return;
        }
        async function load() {
            if (sessionUIInfo !== null) {
                let data: LiftUIInfo[] = await invoke('get_all_lift_infos_for_session',
                    {
                        sessionId: sessionUIInfo?.sessionId
                    }
                )
                .catch((err) => console.log(`Error from rust core: ${err}`)) as LiftUIInfo[];
                setLiftInfos(data);
            }
        }
        load();
    }, [infosUpdated, sessionUIInfo?.sessionId]);

    const titleToColorMap = useTitleToColorMap(theme);
    const workoutColor = useMemo(() => {
        if (sessionTypeName != null){
            return titleToColorMap[sessionTypeName];
        }
    }, [sessionTypeName]);

    const titleToHeaderMap: Record<string, string> = useMemo(() => {
        return {
            "Run" : "Running",
            "Lift" : "Lifting",
            "BJJ" : "BJJ",
            "" : "",
        }
    }, []);
    const titleToIconMap = useTitleToIconMap(1.0);

    return <Box sx={{background: `linear-gradient(225deg, ${workoutColor} 60%, ${secondaryBgColor})`, 
                width: '100%', minHeight: "100vh", zIndex: 100, 
                padding: "20px", 
                display: "flex", flexDirection: "column", alignItems: "center"}}>
            <Paper sx={{width: "100%", padding: "20px", borderRadius: "100px"}}>
                <Stack direction="row" justifyContent="center" alignItems="center">
                    <Box>
                        { titleToIconMap[sessionTypeName] }
                    </Box>
                    <Box sx={{pl: 2}}>
                    <Typography align="center" color="textPrimary" variant="h6">
                        { titleToHeaderMap[sessionTypeName] }
                    </Typography>
                    </Box>
                </Stack>
            </Paper>

            <Box width="100%" mt={3}>
                <Card sx={{width: "100%", p: 3}}>
                    <Box display="flex" flexDirection="row" justifyContent="center">
                        <QueryBuilderIcon />
                        <Typography variant="h6" ml={2}>Duration</Typography>
                    </Box>
                    <Box pt={2} display="flex" flexDirection="column" alignItems="center"> 
                    <Typography variant="subtitle1" pl={0} mt={0} mb={1}>
                        Start Time
                    </Typography>                   
                    <LocalizationProvider dateAdapter={AdapterDayjs}>
                        <MobileDateTimePicker 
                                sx={{
                                    width: "100%",
                                }}
                                label="Date & Time" 
                                value={workoutStartTime} 
                                onChange={(newVal) => {
                                    setWorkoutStartTime(dayjs(newVal));
                                    
                                    // infoUpdatedCallback();
                                }}
                                onClose={() => {
                                    let durationUpdate: DurationUpdate = {
                                        startRfc3339: workoutStartTime.toISOString(),
                                        // endRfc3339: null,
                                    };
                                    invoke("set_session_time", {
                                        duration: durationUpdate,
                                        sessionId: sessionUIInfo?.sessionId,
                                    });
                                    infoUpdatedCallback();
                                }}
                            />
                        <Typography variant="body1" pl={0} mt={2} mb={2}>
                            Elapsed Time
                        </Typography>
                        <DurationPicker 
                            totalMins={workoutTotalMins}
                            onChange={(newTotalMins) => {
                                let durationUpdate: DurationUpdate = {
                                    startRfc3339: workoutStartTime.toISOString(),
                                    endOrElapsed: { elapsedMins: newTotalMins }
                                };
                                invoke("set_session_time", {
                                    duration: durationUpdate,
                                    sessionId: sessionUIInfo?.sessionId,
                                });

                                infoUpdatedCallback();
                            }}
                        />
                    </LocalizationProvider>
                    </Box>
                </Card>
            </Box>

            <Stack direction="column" spacing="5px" height="100%" margin={3} width="100%">
                {liftInfos?.map((info, i) => mapLiftInfoToLiftDisplayInfo(workoutStartTime, info, i, infoUpdatedCallback))}

                { runningDistanceDisplay(props.sessionId, sessionUIInfo, infoUpdatedCallback) }
            </Stack>

            <Box display="flex" flexDirection="row" justifyContent="end" width="100%"
                    mb={3}>
                <Button 
                    onClick={props.closeButtonInfo.onClick}
                    variant="contained" 
                    color="error" 
                    sx={{mr: 4, borderRadius: "20px"}}
                > { props.closeButtonInfo.text } </Button>
                {
                    (sessionTypeName === "Lift") ? <Fab color="primary" aria-label="add"
                        onClick={() => setBackDropOpen(true)} >
                        <AddIcon />
                    </Fab> : <></>
                }
                <Backdrop sx={(theme) => ({ color: '#fff', zIndex: theme.zIndex.drawer + 1 })}
                        open={backdropOpen}
                        // onClick={() => setBackDropOpen(false)}
                    >
                        {
                            (sessionUIInfo !== null) ? <SelectWorkout 
                                closeBackdropCallback={() => setBackDropOpen(false)} 
                                liftUpdatedCallback={infoUpdatedCallback}
                                sessionId={sessionUIInfo.sessionId}
                                /> : <></>
                        }
                        
                </Backdrop>
            </Box>
            
            <Stack direction="column" spacing="5px" height="100%" margin={3} width="100%" pb={10}>
                { notesDisplay(props.sessionId, sessionUIInfo, infoUpdatedCallback) }

                <Box sx={{mb: "100px", width: "100%"}}>
                <Card sx={{width: "100%", p: 4, display: "flex", flexDirection: "column", alignItems: "center"}}>
                    <Box display="flex" flexDirection="row" justifyContent="center">
                        <InfoIcon sx={{mr: 2}} />
                        <Typography textAlign="center" variant="h6">Workout Summary</Typography>
                    </Box>
                    
                    <Box sx={{pt: 2, display: "flex", flexDirection: "row", alignItems: "center", justifyContent: "space-around", height: "100%"}}>
                        {
                            liftsCompletedCard(sessionTypeName, sessionUIInfo)
                        }
                        <Box p={2} />
                        <Box flexDirection="column" alignItems="center">
                            <Box padding={1}><Typography fontFamily="Orbitron" variant="h4">
                                { 
                                    sessionUIInfo ? dayjs.duration(sessionUIInfo.timeDeltaMs).format("HH:mm") : "00:00"
                                }
                            </Typography></Box>
                            <Box><Typography variant="subtitle2" align="center">Workout duration</Typography></Box>
                        </Box>
                    </Box>
                    {
                        areasWorkedCard(sessionTypeName, sessionUIInfo)
                    }
                </Card>
                </Box>
            </Stack>
        </Box>
}

function mapLiftInfoToLiftDisplayInfo(workoutStartTime: Dayjs, info: LiftUIInfo, i: number, liftUpdated: () => void) {
    const weighted = "weighted" in info.sets;
    const sets = (weighted ? info.sets.weighted : info.sets.unWeighted) as LiftSet[];
    

    return <LiftDisplay key={`lift_display_component_${info.name}_liftset_${i}`} 
                exerciseId={info.exerciseId}
                name={info.name} 
                liftSets={sets} 
                weighted={weighted} 
                active={info.active} 
                liftTypeId={info.liftTypeId}
                liftUpdatedCallback={liftUpdated} 
                startTime={workoutStartTime}
            />   
}

function liftsCompletedCard(sessionTypeName: SessionTypeName, sessionUIInfo: SessionUIInfo|null) {
    if (sessionUIInfo != null && sessionTypeName === "Lift") {
        return <Box sx={{borderRadius: "10px", display: "flex", flexDirection: "column", justifyContent: "center", alignItems: "left"}}>
            <Box padding={1} pl={3}>
                <Typography variant="h4" fontWeight={500}>
                    { sessionUIInfo.sessionUiType.lift?.liftCount }
                </Typography>
            </Box>
            <Box><Typography variant="subtitle2">lifts completed</Typography></Box>
        </Box>
    } else {
        return <></>
    }    
}

function areasWorkedCard(sessionTypeName: SessionTypeName, sessionUIInfo: SessionUIInfo|null) {
    if (sessionUIInfo != null && sessionTypeName === "Lift") {
        return <Card sx={{bgcolor: "InfoBackground", mt: 3}}>
                <Box p={3} 
                    display="flex" 
                    flexDirection="column" 
                    alignItems="center" 
                    justifyContent="center"
                    // minWidth="80%"
                    pl={5}
                    pr={5}
                >
                    <Typography variant="body1">
                        Areas worked
                    </Typography>
                    <Box
                        display="flex"
                        flexDirection="row"
                        flexWrap="wrap"
                    >
                        {   
                            (sessionUIInfo !== null && sessionUIInfo.sessionUiType.lift !== undefined && sessionUIInfo.sessionUiType.lift?.categoryNames.length > 0) ? 
                                sessionUIInfo.sessionUiType.lift.categoryNames.map((cat: string, i: number) => <Chip key={`lift_cat_chip-${i}`} label={cat} />)
                            : <Typography variant="body2" p={1}>None yet</Typography>
                        }
                    </Box>
                </Box>
                </Card>
    } else {
        return <></>
    }
}

function runningDistanceDisplay(sessionId: UUID|null, sessionUIInfo: SessionUIInfo|null, infoUpdatedCallback: () => void) {
    if (sessionId != null && sessionUIInfo != null && sessionUIInfo.sessionUiType.run != null) {
        return <DistanceDisplay 
            sessionId={sessionId}
            distance={sessionUIInfo.sessionUiType.run.distance} 
            infoUpdatedCallback={infoUpdatedCallback}
        />
    }
}

function notesDisplay(sessionId: UUID|null, sessionUIInfo: SessionUIInfo|null, infoUpdatedCallback: () => void) {
    // if (sessionId != null && sessionUIInfo != null && sessionUIInfo.sessionUiType.run != null) {
    if (sessionId != null && sessionUIInfo != null) {
        return <NotesDisplay
                    sessionId={sessionId}
                    notes={sessionUIInfo?.notes} 
                    infoUpdatedCallback={infoUpdatedCallback}
                />
    }
}