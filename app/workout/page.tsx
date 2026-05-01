"use client"
import { Box, Card, Collapse, Paper, Stack, Table, TableBody, TableCell, TableContainer, TableRow, TextField, Typography, useTheme } from "@mui/material";
import FitnessCenterIcon from '@mui/icons-material/FitnessCenter';
import AddCircleIcon from '@mui/icons-material/AddCircle';
import CheckCircleIcon from '@mui/icons-material/CheckCircle';
import '@fontsource/orbitron/400.css';
import '@fontsource/orbitron/700.css';
import { useState } from "react";

export default function Home() {
    const theme = useTheme();
    const workoutColor = theme.palette.lifting.main;
    const secondaryBgColor = '#f500d7';
    const defaultBgColor = theme.palette.background.default;

    // WILL BE MOVED TO NEW SUB-WORKOUT COMPONENT
    const [newSetOpened, setNewSetOpen] = useState(false);
    // ---- WILL BE MOVED TO NEW SUB-WORKOUT COMPONENT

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
                <Card sx={{p: 2, pl: 3, pr: 3, borderRadius: "20px", width: "100%"}}>
                    <Stack direction="row" justifyContent="space-between" width="100%">
                    <Box flexGrow={3}><Typography variant="subtitle1">Pull ups</Typography></Box>
                    <Box sx={{}} flexGrow={1}>
                    <TableContainer component={Paper} sx={{}}>
                    <Table size="small" sx={{border: "none", "& *" : {borderBottom: "None"}}}>
                        <TableBody>
                            <TableRow>
                                <TableCell align="center">8</TableCell>
                                {/* <TableCell padding="none" align="center">x</TableCell>
                                <TableCell align="center">75lb</TableCell> */}
                            </TableRow>
                            <TableRow>
                                <TableCell align="center">6</TableCell>
                                {/* <TableCell padding="none" align="center">x</TableCell>
                                <TableCell align="center">6lb</TableCell> */}
                            </TableRow>
                        </TableBody>
                    </Table>
                    </TableContainer>
                    </Box>
                    </Stack>
                </Card>
                <Card sx={{p: 2, pl: 3, pr: 3, borderRadius: "20px", width: "100%"}}>
                    <Stack direction="row" justifyContent="space-between" width="100%">
                    <Box flexGrow={1}><Typography variant="subtitle1">Seated cable row</Typography></Box>
                    <Box sx={{}} flexGrow={1}>
                    <TableContainer component={Paper} sx={{}}>
                    <Table size="small" sx={{border: "none", "& *" : {borderBottom: "None"}}}>
                        <TableBody>
                            <TableRow>
                                <TableCell align="center">10</TableCell>
                                <TableCell padding="none" align="center">x</TableCell>
                                <TableCell align="center">135lb</TableCell>
                            </TableRow>
                            <TableRow>
                                <TableCell align="center">9</TableCell>
                                <TableCell padding="none" align="center">x</TableCell>
                                <TableCell align="center">100lb</TableCell>
                            </TableRow>
                        </TableBody>
                    </Table>
                    </TableContainer>
                    </Box>
                    </Stack>
                </Card>
                <Box height="10px" />
                <Card sx={{background: `linear-gradient(45deg, ${defaultBgColor}, rgba(0,0,0,0.3))`, pt: 2, pl: 3, pr: 3, pb: 6, border: "4px solid white", borderRadius: "20px", width: "100%"}}>
                    <Box display="grid" gridTemplateColumns="1fr 1fr">
                    <Box flexGrow={3}><Typography variant="subtitle1">RDL</Typography></Box>
                    {/* <Box>
                        <Typography align="right">10 x 75lb</Typography>
                        <Typography align="right">9 x 6lb</Typography>
                    </Box> */}
                    <Box sx={{}} flexGrow={1}>
                    <Box>
                        <TableContainer component={Paper} sx={{}}>
                        <Table size="small" sx={{border: "none", "& *" : {borderBottom: "None"}}}>
                            <TableBody>
                                <TableRow>
                                    <TableCell align="center">10</TableCell>
                                    <TableCell padding="none" align="center">x</TableCell>
                                    <TableCell align="center">75lb</TableCell>
                                </TableRow>
                                <TableRow>
                                    <TableCell align="center">9</TableCell>
                                    <TableCell padding="none" align="center">x</TableCell>
                                    <TableCell align="center">60lb</TableCell>
                                </TableRow>
                            </TableBody>
                        </Table>
                        </TableContainer>
                    </Box>
                    <Box display="flex" flexDirection="row" justifyContent="flex-end" position="relative" flexShrink="0" pb="20px">
                        <Box position="absolute" right={0} display="flex" flexDirection="row">
                            <Box margin="0px" width="fit-content" display="flex" justifyContent="center" alignItems="center" sx={ newSetOpened ? {transition: "transform 0.3s", transform: "rotate(0.125turn)"} : {transition: "transform 0.3s", transform: "rotate(0turn)"}}>
                                <AddCircleIcon onClick={() => setNewSetOpen(!newSetOpened)} />
                            </Box>
                            <Box pt={1} pb={1}>
                                <Collapse orientation="horizontal" in={newSetOpened} collapsedSize="0px">
                                    <Box sx={{ml: 1, whiteSpace: "nowrap"}} display="flex" flexDirection="row" alignItems="center">
                                        <TableContainer component={Paper} sx={{margin: 0, minWidth: "150px", borderRadius: "100px"}}>
                                        <Table size="small" sx={{border: "none", "& *" : {borderBottom: "None"}}}>
                                        <TableBody>
                                        <TableRow>
                                            <TableCell padding="normal" align="center"><Stack direction="row" alignItems="center"><TextField id="standard-basic" variant="standard" /></Stack></TableCell>
                                            {/* <TableCell padding="none" align="center">reps<Box width="50px" /></TableCell> */}
                                            <TableCell padding="none" align="center">x</TableCell>
                                            <TableCell align="center"><Stack direction="row" alignItems="center"><TextField id="standard-basic" variant="standard" />lb</Stack></TableCell>
                                        </TableRow>
                                        </TableBody>
                                        </Table>
                                        </TableContainer>
                                        <Box><CheckCircleIcon /></Box>
                                    </Box>
                                </Collapse>
                            </Box>
                        </Box>
                    </Box>
                    </Box>
                    </Box>
                </Card>
            </Stack>
            <Box sx={{mb: "100px", width: "100%"}}>
                <Card sx={{width: "100%", p: 4, display: "flex", flexDirection: "column"}}>
                    <Typography>Workout Summary</Typography>
                    <Box sx={{pt: 2, display: "flex", flexDirection: "row", alignItems: "center", justifyContent: "space-between", height: "100%"}}>
                        <Box sx={{borderRadius: "10px", display: "flex", flexDirection: "column", justifyContent: "center", alignItems: "left"}}>
                            <Box padding={1} pl={3}><Typography variant="h4" fontWeight={500}>2</Typography></Box>
                            <Box><Typography variant="subtitle2">workouts completed</Typography></Box>
                            {/* <Box sx={{height: "10%"}} />
                            <Box><Typography variant="h5" fontWeight={500}>3</Typography><Typography variant="subtitle2">resting days</Typography></Box> */}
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