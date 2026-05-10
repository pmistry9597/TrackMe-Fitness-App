import { Box, Card, Collapse, Paper, Stack, SxProps, Table, TableBody, TableCell, TableContainer, TableRow, TextField, Theme, Typography, useTheme } from "@mui/material";
import AddCircleIcon from '@mui/icons-material/AddCircle';
import CheckCircleIcon from '@mui/icons-material/CheckCircle';
import { useMemo, useState } from "react";
import { invoke } from '@tauri-apps/api/core';

export interface LiftSet {
    reps: number,
    weightLb?: number,
}

export interface LiftInfoProps {
    name: string,
    liftSets: LiftSet[],
    weighted: boolean,
    active?: boolean,
    liftUpdatedCallback: () => void,
}

export default function LiftDisplay(props: LiftInfoProps) {
    const theme = useTheme();
    const defaultBgColor = theme.palette.background.default;
    const [newSetOpened, setNewSetOpen] = useState(false);

    const isActive = "active" in props && props.active;
    const activeCardSx = useMemo(() => isActive ? {background: `linear-gradient(45deg, ${defaultBgColor}, rgba(0,0,0,0.3))`, border: "4px solid white"} : {}, [isActive]);

    const [repsInput, setRepsInput] = useState("");
    const [weightLbInput, setWeightLbInput] = useState("");
    function resetFields() {
        setWeightLbInput("");
        setRepsInput("");
        setNewSetOpen(false);
    }

    return <Card sx={{...activeCardSx, pt: 2, pl: 3, pr: 3, pb: 6, borderRadius: "20px", width: "100%"}}>
                    <Box display="grid" gridTemplateColumns={props.weighted ? "1fr 1fr" : "3fr 2fr"}>
                    <Box flexGrow={3}><Typography variant="subtitle1">{props.name}</Typography></Box>
                    <Box sx={{}} flexGrow={1}>
                    <Box>
                        <TableContainer component={Paper} sx={{}}>
                        <Table size="small" sx={{border: "none", "& *" : {borderBottom: "None"}}}>
                            <TableBody>
                                {props.liftSets.map((liftSet, i) =>
                                    <TableRow key={`lift_info_component_${props.name}_liftset_${i}`}>
                                        <TableCell align="center">{liftSet.reps}</TableCell>
                                        {
                                            props.weighted ? <>
                                                <TableCell padding="none" align="center">x</TableCell>
                                                <TableCell align="center">{liftSet.weightLb}lb</TableCell>
                                            </> : <></>
                                        }
                                    </TableRow>
                                )}
                            </TableBody>
                        </Table>
                        </TableContainer>
                    </Box>
                    {isActive ?
                        <Box display="flex" flexDirection="row" justifyContent="flex-end" position="relative" flexShrink="0" pb="20px">
                            <Box position="absolute" right={0} display="flex" flexDirection="row">
                                <Box margin="0px" width="fit-content" display="flex" justifyContent="center" alignItems="center" sx={ newSetOpened ? {transition: "transform 0.3s", transform: "rotate(0.125turn)"} : {transition: "transform 0.3s", transform: "rotate(0turn)"}}>
                                    <AddCircleIcon onClick={() => setNewSetOpen(!newSetOpened)} />
                                </Box>
                                <Box pt={1} pb={1}>
                                    <Collapse orientation="horizontal" in={newSetOpened} collapsedSize="0px">
                                        <Box sx={{ml: 1, whiteSpace: "nowrap"}} display="flex" flexDirection="row" alignItems="center">
                                            <TableContainer component={Paper} sx={{margin: 0, borderRadius: "100px"}}>
                                            <Table size="small" sx={{border: "none", "& *" : {borderBottom: "None"}}}>
                                            <TableBody>
                                            <TableRow>
                                                <TableCell padding="normal" align="center">
                                                    <Stack direction="row" alignItems="center">
                                                    <TextField value={repsInput} onChange={(event) => setRepsInput(event.target.value)} sx={{minWidth: "30px"}} slotProps={{htmlInput: {sx: (theme) => ({ ...theme.typography.subtitle2, textAlign: "center" })}}} id="standard-basic" variant="standard" />
                                                    </Stack>
                                                </TableCell>
                                                {props.weighted ?
                                                    <>
                                                        <TableCell padding="none" align="center">x</TableCell>
                                                        <TableCell align="center">
                                                            <Stack direction="row" alignItems="center">
                                                                <TextField value={weightLbInput} onChange={(event) => setWeightLbInput(event.target.value)} sx={{minWidth: "30px"}} slotProps={{htmlInput: {sx: { ...theme.typography.subtitle2, textAlign: "center" }}}} id="standard-basic" variant="standard" />
                                                                <Typography variant="subtitle2">lb</Typography>
                                                            </Stack>
                                                        </TableCell>
                                                    </> : <></>
                                                }
                                            </TableRow>
                                            </TableBody>
                                            </Table>
                                            </TableContainer>
                                            <Box><CheckCircleIcon onClick={() => invoke("add_set", 
                                                {
                                                    liftName: "RDL", 
                                                    liftSets: { weighted: [{reps: Number(repsInput), weightLb: Number(weightLbInput)}] }
                                                })
                                                .then(() => {props.liftUpdatedCallback(); resetFields()})
                                                .catch((err) => console.log("Error from add_set:", err))} /></Box>
                                        </Box>
                                    </Collapse>
                                </Box>
                            </Box>
                        </Box>
                        : <></>
                    }
                    </Box>
                    </Box>
                </Card>
}