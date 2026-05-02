"use client"
import { Box, Card, Paper, Stack, Table, TableBody, TableCell, TableContainer, TableRow, Typography, useTheme } from "@mui/material";
import FitnessCenterIcon from '@mui/icons-material/FitnessCenter';
import '@fontsource/orbitron/400.css';
import '@fontsource/orbitron/700.css';
import LiftInfo from "./lift-info";

export default function Home() {
    const theme = useTheme();
    const workoutColor = theme.palette.lifting.main;
    const secondaryBgColor = '#f500d7';

    return <main>
        <Box sx={{background: `linear-gradient(225deg, ${workoutColor} 60%, ${secondaryBgColor})`, width: '100%', height: "100%", zIndex: 100, padding: "20px", position: 'fixed', left: 0, right: 0, display: "flex", flexDirection: "column", alignItems: "center"}}>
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
                <LiftInfo name="Pull up" liftSets={[{reps: 8}, {reps: 6}]} />
                <LiftInfo name="Seated cable row" liftSets={[{reps: 10, weightLb: 135}, {reps: 9, weightLb: 100}]} />
                <Box height="10px" />
                <LiftInfo name="RDL" liftSets={[{reps: 10, weightLb: 75}, {reps: 9, weightLb: 60}]} active />
            </Stack>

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
    </main>
}