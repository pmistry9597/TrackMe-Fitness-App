"use client"
import { Backdrop, Box, Card, Fab, Paper, Stack, Typography, useTheme } from "@mui/material";
import FitnessCenterIcon from '@mui/icons-material/FitnessCenter';
import AddIcon from '@mui/icons-material/Add';
import '@fontsource/orbitron/400.css';
import '@fontsource/orbitron/700.css';
import LiftDisplay from "./lift-display";
import { invoke } from '@tauri-apps/api/core';
import { useEffect, useState } from "react";
import { SelectWorkout } from "./select_workout";
import { UUID } from "crypto";

interface LiftSet {
    reps: number,
    weightLb?: number,
}

interface LiftInfo {
    exerciseId: UUID,
    name: string,
    sets: | {weighted?: LiftSet[]; unWeighted?: LiftSet[]},
    active: boolean,
}

export default function Home() {
    const theme = useTheme();
    const workoutColor = theme.palette.lifting.main;
    const secondaryBgColor = theme.palette.appSecondary.main;

    const [retrieveLiftInfos, setRetrieveLiftInfos] = useState(false);
    function liftUpdated() {
        setRetrieveLiftInfos(retrieveLiftInfos => !retrieveLiftInfos)
    }
    const [liftInfos, setLiftInfos] = useState<LiftInfo[]>();

    const [backdropOpen, setBackDropOpen] = useState(false);

    // pulling workouts from rust core
    useEffect(() => {
        async function load() {
            let data: LiftInfo[] = await invoke('get_all_lift_infos')
                .catch((err) => console.log(`Error from rust core: ${err}`)) as LiftInfo[];
            setLiftInfos(data);
        }
        load();
    }, [retrieveLiftInfos]);
    // console.log("Lift infos retrieved:", liftInfos)

    // return <main>
    return <Box sx={{background: `linear-gradient(225deg, ${workoutColor} 60%, ${secondaryBgColor})`, 
                width: '100%', height: "100%", zIndex: 100, 
                padding: "20px", 
                display: "flex", flexDirection: "column", alignItems: "center"}}>
            <Paper sx={{width: "100%", padding: "20px", borderRadius: "100px"}}>
                <Stack direction="row" justifyContent="center" alignItems="center">
                    <Box><FitnessCenterIcon sx={{scale: 1.5}} /></Box>
                    <Box sx={{pl: 2}}>
                    <Typography align="center" color="textPrimary" variant="h6">
                        Current Lifting
                    </Typography>
                    </Box>
                </Stack>
            </Paper>

            <Stack direction="column" spacing="5px" height="100%" margin={3} width="100%">
                {/* mapLiftInfoToLiftDisplayInfo */}
                {/* {liftInfos?.map((info, i) => <LiftDisplay key={`lift_display_component_${info.name}_liftset_${i}`} name={info.name} liftSets={info.sets} />)} */}
                {liftInfos?.map((info, i) => mapLiftInfoToLiftDisplayInfo(info, i, liftUpdated))}
            </Stack>

            <Box display="flex" flexDirection="row" justifyContent="end" width="100%"
                    mb={3}>
                <Fab color="primary" aria-label="add"
                        onClick={() => setBackDropOpen(true)} >
                    <AddIcon />
                </Fab>
                <Backdrop sx={(theme) => ({ color: '#fff', zIndex: theme.zIndex.drawer + 1 })}
                        open={backdropOpen}
                        // onClick={() => setBackDropOpen(false)}
                    >
                        <SelectWorkout 
                                closeBackdropCallback={() => setBackDropOpen(false)} 
                                liftUpdatedCallback={liftUpdated}
                                />
                </Backdrop>
            </Box>

            <Box sx={{mb: "100px", width: "100%"}}>
                <Card sx={{width: "100%", p: 4, display: "flex", flexDirection: "column"}}>
                    <Typography>Workout Summary</Typography>
                    <Box sx={{pt: 2, display: "flex", flexDirection: "row", alignItems: "center", justifyContent: "space-between", height: "100%"}}>
                        <Box sx={{borderRadius: "10px", display: "flex", flexDirection: "column", justifyContent: "center", alignItems: "left"}}>
                            <Box padding={1} pl={3}><Typography variant="h4" fontWeight={500}>2</Typography></Box>
                            <Box><Typography variant="subtitle2">workouts completed</Typography></Box>
                        </Box>
                        <Box flexDirection="column" alignItems="center">
                            <Box padding={1}><Typography fontFamily="Orbitron" variant="h4">02:17:35</Typography></Box>
                            <Box><Typography variant="subtitle2" align="center">Workout duration</Typography></Box>
                        </Box>
                    </Box>
                </Card>
            </Box>
        </Box>
    {/* </main> */}
}

function mapLiftInfoToLiftDisplayInfo(info: LiftInfo, i: number, liftUpdated: () => void) {
    const weighted = "weighted" in info.sets;
    const sets = (weighted ? info.sets.weighted : info.sets.unWeighted) as LiftSet[];
    

    return <LiftDisplay key={`lift_display_component_${info.name}_liftset_${i}`} 
                exerciseId={info.exerciseId}
                name={info.name} 
                liftSets={sets} 
                weighted={weighted} 
                active={info.active} 
                liftUpdatedCallback={liftUpdated} />
        {/* {info.active ? <Box key={`lift_display_spacer_component_${info.name}_liftset_${i}`} height="10px" /> : <></>} */}      
}