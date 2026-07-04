"use client"
import { Box, Card, Paper, Stack, Typography } from "@mui/material";
import DirectionsRunIcon from '@mui/icons-material/DirectionsRun';
import FitnessCenterIcon from '@mui/icons-material/FitnessCenter';
import SportsKabaddiIcon from '@mui/icons-material/SportsKabaddi';
import SegmentedDial from "./dash/segmented-dial";
import WeekActivityChart from "./dash/week-activity-chart";
import ExerciseCircular from "./dash/exercise-circular";
import { DashUiInfo } from "@/types/core_types";
import { useEffect, useState } from "react";
import { invoke } from '@tauri-apps/api/core';


export default function Home() {
    const [dashUiInfo, setDashUiInfo] = useState<DashUiInfo>(
        { 
            runCount: 0, 
            liftCount: 0, 
            runsPerWeekDay: Array(7).fill(0), 
            liftsPerWeekDay: Array(7).fill(0),
            exerciseDays: 0,
            restingDays: 0,
        }
    );

    useEffect(() => {
        async function load() {
            let data = await invoke<DashUiInfo>('get_dash_ui_info')
                .catch((err) => console.log(`Error from rust core: ${err}`));
            if (data != null) {
                setDashUiInfo(data);
            }
        }
        load();
    }, []) 

    return <main>
        <Box sx={{bgcolor: 'background.default', width: "100%", height: "100%", display: "flex", flexDirection: "column", alignItems: "center", justifyContent: "center"}}>

            <Box sx={{padding: "20px", width: "100%", display: "flex", flexDirection: "column", alignItems: "center", justifyContent: "center"}}>
                <Paper sx={{width: "100%", padding: "20px", borderRadius: "100px"}}>
                    <Typography align="center" color="textPrimary" variant="h6">
                    This Week
                    </Typography>
                </Paper>
                <Stack spacing={10} direction="row" style={{}}>
                    <Box sx={{pt: 7, pb: 0, display: "flex", flexDirection: "column", alignItems: "center"}}>
                        {/* <Box sx={{bgcolor: "transparent",flexShrink: 0, p: 0, height: "350px", mt: "-100px", width: "100%", display: "flex", alignItems: "center", justifyContent: "center"}}>
                        <SegmentedDial 
                            runningValue={dashUiInfo.runCount}
                            liftingValue={dashUiInfo.liftCount}
                        />
                        </Box> */}
                        {/* <Box sx={{p: 2}}>
                        <Typography variant="h6">
                            Current Progress
                        </Typography>
                        </Box> */}
                        <Box sx={{p: 0}}>
                            <Stack spacing={5} justifyContent={"space-around"} direction="row" flexWrap="wrap" sx={{}}>
                                <ExerciseCircular 
                                    label="Running"
                                    color="running"
                                    value={dashUiInfo.runCount / 7.0 * 100}
                                    labelValue={dashUiInfo.runCount}
                                    icon={<DirectionsRunIcon sx={{scale: 2.0}} />}
                                    style={{}}
                                    />
                                <ExerciseCircular 
                                    label="Lifting"
                                    color="lifting"
                                    value={dashUiInfo.liftCount / 7.0 * 100}
                                    labelValue={dashUiInfo.liftCount}
                                    icon={<FitnessCenterIcon sx={{scale: 1.5}} />}
                                    style={{transform: "rotate(0.25turn)"}}
                                    />
                                <ExerciseCircular 
                                    label="BJJ"
                                    color="bjj"
                                    value={26}
                                    labelValue={26}
                                    icon={<SportsKabaddiIcon sx={{scale: 1.5}} />}
                                    style={{transform: "rotate(0.5turn)"}}
                                    />
                            </Stack>
                        </Box>
                    </Box>
                </Stack>
                <Box sx={{m: 4, mt: 6}}>
                <Typography variant="h5">
                    Current Progress
                </Typography>
                </Box>
                <Box sx={{mb: "100px", width: "100%"}}>
                    <Card sx={{width: "100%", p: 4, display: "flex", flexDirection: "column"}}>
                        <Typography>Activity this week</Typography>
                        <Box sx={{pt: 2, display: "flex", flexDirection: "row", alignItems: "stretch", height: "100%"}}>
                            <Box sx={{alignSelf: "stretch", flexGrow: 2, display: "flex", flexDirection: "column", justifyContent: "center"}}>
                                <Box><Typography variant="h5" fontWeight={500}>{dashUiInfo.exerciseDays}</Typography><Typography variant="subtitle2">exercise days</Typography></Box>
                                <Box sx={{height: "10%"}} />
                                <Box><Typography variant="h5" fontWeight={500}>{dashUiInfo.restingDays}</Typography><Typography variant="subtitle2">resting days</Typography></Box>
                            </Box>
                            <Box sx={{p: 0, flexGrow: 3}}>
                                <WeekActivityChart 
                                    runsPerWeekDay={dashUiInfo.runsPerWeekDay}
                                    liftsPerWeekDay={dashUiInfo.liftsPerWeekDay}
                                />
                            </Box>
                        </Box>
                    </Card>
                </Box>
                </Box>
        </Box>
    </main>
}