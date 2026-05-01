"use client"
import { Box, Card, Paper, Stack, Typography } from "@mui/material";
import DirectionsRunIcon from '@mui/icons-material/DirectionsRun';
import FitnessCenterIcon from '@mui/icons-material/FitnessCenter';
import SportsKabaddiIcon from '@mui/icons-material/SportsKabaddi';
import SegmentedDial from "./dash/segmented-dial";
import WeekActivityChart from "./dash/week-activity-chart";
import ExerciseCircular from "./dash/exercise-circular";

// declare module '@mui/material/CircularProgress' {
//   interface CircularProgressPropsColorOverrides {
//     ochre: true;
//   }
// }

export default function Home() {
    return <main>
        <Box sx={{bgcolor: 'background.default', width: "100%", height: "100%", display: "flex", flexDirection: "column", alignItems: "center", justifyContent: "center"}}>

                <Box sx={{pb: "150px", padding: "20px", width: "100%", display: "flex", flexDirection: "column", alignItems: "center", justifyContent: "center"}}>
                <Paper sx={{width: "100%", padding: "20px", borderRadius: "100px"}}>
                    <Typography align="center" color="textPrimary" variant="h6">
                    This Week
                    </Typography>
                </Paper>
                <Stack spacing={10} direction="row" style={{}}>
                    <Box sx={{pb: 7, pt: 7, display: "flex", flexDirection: "column", alignItems: "center"}}>
                        <Box sx={{bgcolor: "transparent", p: 0, mt: "-50px", width: "100%", display: "flex", alignItems: "center", justifyContent: "center"}}>
                        <SegmentedDial />
                        </Box>
                        <Box sx={{p: 2, pt: "25px"}}>
                        <Typography variant="h6">
                            Current Progress
                        </Typography>
                        </Box>
                        <Box sx={{p: 0}}>
                            <Stack spacing={5} justifyContent={"space-around"} direction="row" flexWrap="wrap" sx={{pt: 5}}>
                                <ExerciseCircular 
                                    label="Running"
                                    color="running"
                                    value={45}
                                    icon={<DirectionsRunIcon sx={{scale: 1.5}} />}
                                    style={{}}
                                    />
                                <ExerciseCircular 
                                    label="Lifting"
                                    color="lifting"
                                    value={75}
                                    icon={<FitnessCenterIcon sx={{scale: 1.5}} />}
                                    style={{transform: "rotate(0.25turn)"}}
                                    />
                                <ExerciseCircular 
                                    label="BJJ"
                                    color="bjj"
                                    value={26}
                                    icon={<SportsKabaddiIcon sx={{scale: 1.5}} />}
                                    style={{transform: "rotate(0.5turn)"}}
                                    />
                            </Stack>
                        </Box>
                    </Box>
                </Stack>
                <Box sx={{mb: "100px", width: "100%"}}>
                    <Card sx={{width: "100%", p: 4, display: "flex", flexDirection: "column"}}>
                        <Typography>Activity this week</Typography>
                        <Box sx={{pt: 2, display: "flex", flexDirection: "row", alignItems: "stretch", height: "100%"}}>
                            <Box sx={{alignSelf: "stretch", flexGrow: 2, display: "flex", flexDirection: "column", justifyContent: "center"}}>
                                <Box><Typography variant="h5" fontWeight={500}>4</Typography><Typography variant="subtitle2">exercise days</Typography></Box>
                                <Box sx={{height: "10%"}} />
                                <Box><Typography variant="h5" fontWeight={500}>3</Typography><Typography variant="subtitle2">resting days</Typography></Box>
                                {/* <Box sx={{height: "10%"}} />
                                <Box><Typography variant="h5" fontWeight={500}>5</Typography><Typography variant="subtitle2">total sessions</Typography></Box> */}
                            </Box>
                            <Box sx={{p: 0, flexGrow: 3}}>
                                <WeekActivityChart />
                            </Box>
                        </Box>
                    </Card>
                </Box>
                </Box>
        </Box>
    </main>
}