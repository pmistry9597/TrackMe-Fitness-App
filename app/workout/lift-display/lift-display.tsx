"use client"
import { Backdrop, Box, Card, Collapse, Fab, Paper, Stack, Table, TableBody, TableCell, TableContainer, TableRow, TextField, Typography, useTheme } from "@mui/material";
import AddCircleIcon from '@mui/icons-material/AddCircle';
import CheckCircleIcon from '@mui/icons-material/CheckCircle';
import CheckIcon from '@mui/icons-material/Check';
import CloseIcon from '@mui/icons-material/Close';
import EditIcon from '@mui/icons-material/Edit';
import DeleteIcon from '@mui/icons-material/Delete';
import ArrowDropUpIcon from '@mui/icons-material/ArrowDropUp';
import ArrowDropDownIcon from '@mui/icons-material/ArrowDropDown';
import TimelineIcon from '@mui/icons-material/Timeline';
import { useEffect, useMemo, useState } from "react";
import { invoke } from '@tauri-apps/api/core';
import { UUID } from "crypto";
import { LiftSet } from "@/types/core_types";

export type LiftDisplayProps = {
    exerciseId: UUID,
    name: string,
    liftSets: LiftSet[],
    weighted: boolean,
    active?: boolean,
    liftUpdatedCallback: () => void,
};

export default function LiftDisplay(props: LiftDisplayProps) {
    const theme = useTheme();
    const appSecondary = theme.palette.appSecondary.main;
    const defaultBgColor = theme.palette.background.default;
    const [newSetOpened, setNewSetOpen] = useState(false);

    // const isActive = "active" in props && props.active;
    const isActive = true;
    // TODO: Decide when to use card transparency.
    // const activeCardSx = useMemo(() => isActive ? {background: `linear-gradient(45deg, ${defaultBgColor}, rgba(0,0,0,0.3))`, border: "2px solid white"} : {}, [isActive]);
    const activeCardSx = useMemo(() => isActive ? {background: `rgba(0,0,0,0.8)`, } : {}, [isActive]);
    // const activeCardSx = {};

    const [repsInput, setRepsInput] = useState("");
    const [weightLbInput, setWeightLbInput] = useState("");
    function resetFields() {
        setWeightLbInput("");
        setRepsInput("");
        setNewSetOpen(false);
    }

    const [editActive, setEditActive] = useState(false);
    const [liftSetsEditInput, setLiftSetsEditInput] = useState<LiftSet[]>([]);
    useEffect(() => {
        setLiftSetsEditInput(structuredClone(props.liftSets))
    }, [editActive, props.liftSets]);
    // const liftSetsEditInput = useMemo(() => structuredClone(props.liftSets), [editActive]);

    const [trendsOpen, setTrendsOpen] = useState(false);

    const [toDelete, setToDelete] = useState(false);

    return <Card sx={{...activeCardSx, pt: 2, pl: 3, pr: 3, pb: 6, borderRadius: "20px", width: "100%"}}>
                    <Box display="grid" gridTemplateColumns={editActive ? "3fr 5fr" : "4fr 5fr"}>
                    <Box gridColumn="span 2">
                        <Typography variant="subtitle1">{props.name}</Typography>
                    </Box>
                    <Box flexGrow={3} position="relative" height="100%" display="flex" flexDirection="column" alignItems="start">
                        <Box height="1em" />
                        <Box display="flex" flexDirection="row" alignItems="center">
                            <Box onClick={() => setEditActive((prev) => !prev)} 
                                            alignSelf="flex-start" 
                                            sx={{p: "5px", borderRadius: '100px', 
                                                // border: `3px solid ${editActive ? customSecondary : 'rgba(1,1,1,0)'}`
                                                boxShadow: editActive ? `0 0 3px 3px ${appSecondary}` : '',
                                                // position: "absolute", bottom: 0,
                                            }}
                                            display="flex" alignItems="center" justifyContent="center">
                                {editActive ? <CloseIcon /> : <EditIcon />}            
                                
                            </Box>
                            <Box display={editActive ? "flex" : "none"} justifyContent="center" flexDirection="row">
                                <Box p="5px" ml={2}>
                                {/* display: editActive ? "inherit" : "none"}}> */}
                                    <CheckIcon 
                                        onClick={() => {
                                            invoke("update_set", {
                                                exerciseId: props.exerciseId,
                                                liftSets: props.weighted ? { "weighted" : liftSetsEditInput } : { "unWeighted" : liftSetsEditInput },
                                            })
                                            .then(() => {
                                                props.liftUpdatedCallback();
                                                setEditActive(false);})  
                                            .catch(err => console.log(`Error from update_set: ${err}`))
                                        }}
                                        />
                                </Box>
                                <Box ml={1} p="5px">
                                    <DeleteIcon 
                                        onClick={() => {
                                            setToDelete(true);
                                        }}
                                        />
                                </Box>
                            </Box>
                            <Backdrop open={toDelete} 
                                    sx={(theme) => ({ color: '#fff', zIndex: theme.zIndex.drawer + 1 })}>
                                <Box>
                                        <Box><Typography variant="h4">Delete lift?</Typography></Box>
                                        <Box display="flex" flexDirection="row" justifyContent="space-between" mt={5}>
                                            <Fab onClick={() => {
                                                invoke("remove_lift", {
                                                    exerciseId: props.exerciseId,
                                                })
                                                .then(() => {
                                                    setToDelete(false);
                                                    props.liftUpdatedCallback();
                                                })  
                                                .catch(err => console.log(`Error from remove_lift: ${err}`))
                                            }}
                                            >
                                                <DeleteIcon />
                                            </Fab>
                                            <Fab onClick={() => setToDelete(false)}>
                                                <CloseIcon />
                                            </Fab>
                                        </Box>
                                </Box>
                            </Backdrop>
                        </Box>
                        <Box
                            onClick={() => {
                                setTrendsOpen(prev => !prev);
                            }} 
                            sx={{
                                mt: 2,
                                p: "5px",
                                borderRadius: "100px",
                                boxShadow: trendsOpen ? `0 0 3px 3px ${appSecondary}` : '',
                            }}
                        >
                            <TimelineIcon 
                                sx={{
                                    scale: 1.2,
                                }}
                            />
                        </Box>

                    </Box>

                    <Box sx={{}} >
                    <Box>
                        <TableContainer component={Paper} sx={{}}>
                        <Table size="small" sx={{border: "none", "& *" : {borderBottom: "None"}}}>
                            <TableBody>
                                {(editActive ? liftSetsEditInput : props.liftSets).map((liftSet, i) =>
                                    <TableRow key={`lift_info_component_${props.name}_liftset_${i}`}>
                                        {editActive ?
                                            <TableCell align="center" padding="none" sx={{textWrap: "nowrap"}}>
                                                <CloseIcon onClick={() => setLiftSetsEditInput((prev) => {
                                                        const curr = structuredClone(prev);
                                                        curr.splice(i, 1);
                                                        return curr;
                                                    })} />
                                            </TableCell>
                                            : <></> 
                                        }
                                        <TableCell align="center" sx={{ display: "flex", flexDirection: "row", justifyContent: "center"}}>
                                            {editActive ? 
                                                <TextField value={liftSetsEditInput[i].reps} 
                                                            onChange={(event) => setLiftSetsEditInput((prev) => {
                                                                const curr = structuredClone(prev); 
                                                                curr[i].reps = Number(event.target.value); 
                                                                return curr;})} 
                                                            sx={{minWidth: "30px"}} slotProps={{htmlInput: {sx: (theme) => ({ ...theme.typography.body2, textAlign: "center", p: "2px" })}}} 
                                                            id="standard-basic" variant="standard" />
                                                : <Typography variant="body2" sx={{p: "1px"}}>{liftSet.reps}</Typography>
                                            }
                                        </TableCell>
                                        {
                                            props.weighted ? <>
                                                <TableCell padding="none" align="center" sx={{pb: 0}}>
                                                    <Typography variant="body2">x</Typography>
                                                </TableCell>
                                                <TableCell align="center" sx={{ textWrap: "nowrap", display: "flex", alignItems: "center", justifyContent: "center"}}>
                                                    {editActive ? 
                                                        <TextField value={liftSetsEditInput[i].weightLb} 
                                                            onChange={(event) => setLiftSetsEditInput((prev) => {
                                                                const curr = structuredClone(prev); 
                                                                curr[i].weightLb = Number(event.target.value); 
                                                                return curr;})} 
                                                            sx={{minWidth: "30px"}} slotProps={{htmlInput: {sx: (theme) => ({ ...theme.typography.body2, textAlign: "center", p: "2px" })}}} 
                                                            id="standard-basic" variant="standard" />
                                                        : <Typography variant="body2" sx={{p: "1px"}}>{liftSet.weightLb}</Typography>
                                                    }
                                                    <Typography variant="body2">lb</Typography>
                                                </TableCell>
                                            </> : <></>
                                        }
                                        {editActive ?   <>
                                            <TableCell align="center" padding="none" sx={{textWrap: "nowrap"}}>
                                                
                                                {i > 0 ? // can only move up if not beginning element
                                                    <ArrowDropUpIcon onClick={() => setLiftSetsEditInput((prev) => {
                                                        const curr = structuredClone(prev); 
                                                        [curr[i-1], curr[i]] = [curr[i], curr[i-1]];
                                                        return curr;
                                                    })} /> 
                                                    : <ArrowDropUpIcon sx={{visibility: "hidden"}} />
                                                }
                                            {/* </TableCell>
                                            <TableCell align="center" padding="none" sx={{textWrap: "nowrap"}}> */}
                                                {i < (liftSetsEditInput.length - 1) ? // can only move down if not last
                                                    <ArrowDropDownIcon onClick={() => setLiftSetsEditInput((prev) => {
                                                        const curr = structuredClone(prev); 
                                                        [curr[i+1], curr[i]] = [curr[i], curr[i+1]];
                                                        return curr;
                                                    })} /> 
                                                    : <ArrowDropDownIcon sx={{visibility: "hidden"}} />
                                                }
                                                
                                            </TableCell>
                                            {/* <TableCell align="center" padding="none" sx={{textWrap: "nowrap"}}>
                                                <CloseIcon onClick={() => setLiftSetsEditInput((prev) => {
                                                        const curr = structuredClone(prev);
                                                        curr.splice(i, 1);
                                                        return curr;
                                                    })} />
                                            </TableCell> */}
                                            </> : <></>
                                        }
                                    </TableRow>
                                )}
                            </TableBody>
                        </Table>
                        </TableContainer>
                    </Box>
                    
                    {/* {isActive ?  */}
                    {true ? // TODO: when to disable editing or not, will likely do this when we have live workout tracking vs. simply adding a workout
                        <Box display="flex" flexDirection="row" justifyContent="flex-end" position="relative" flexShrink="0" pb="20px">
                            <Box position="absolute" right={0} display="flex" flexDirection="row">
                                <Box margin="0px" mr={1} width="fit-content" display="flex" justifyContent="center" alignItems="center" 
                                        sx={ newSetOpened ? {transition: "transform 0.3s", transform: "rotate(0.125turn)"} 
                                            : {transition: "transform 0.3s", transform: "rotate(0turn)"}}>
                                    <AddCircleIcon onClick={() => setNewSetOpen(!newSetOpened)} />
                                </Box>
                                <Box pt={1} pb={1}>
                                    <Collapse orientation="horizontal" in={newSetOpened} collapsedSize="0px">
                                        <Box sx={{whiteSpace: "nowrap"}} display="flex" flexDirection="row" alignItems="center">
                                            <TableContainer component={Paper} sx={{margin: 0, borderRadius: "100px"}}>
                                            <Table size="small" sx={{border: "none", "& *" : {borderBottom: "None"}}}>
                                            <TableBody>
                                            <TableRow>
                                                <TableCell padding="normal" align="center">
                                                    <Stack direction="row" alignItems="center">
                                                    <TextField value={repsInput} onChange={(event) => setRepsInput(event.target.value)} 
                                                            sx={{width: "28px"}} slotProps={{htmlInput: {sx: (theme) => ({ ...theme.typography.body2, textAlign: "center" })}}} 
                                                            id="standard-basic" variant="standard" />
                                                    </Stack>
                                                </TableCell>
                                                {props.weighted ?
                                                    <>
                                                        <TableCell padding="none" align="center">x</TableCell>
                                                        <TableCell align="center">
                                                            <Stack direction="row" alignItems="center">
                                                                <TextField value={weightLbInput} onChange={(event) => setWeightLbInput(event.target.value)} 
                                                                        sx={{width: "28px"}} slotProps={{htmlInput: {sx: { ...theme.typography.body2, textAlign: "center" }}}} 
                                                                        id="standard-basic" variant="standard" />
                                                                <Typography variant="subtitle2">lb</Typography>
                                                            </Stack>
                                                        </TableCell>
                                                    </> : <></>
                                                }
                                            </TableRow>
                                            </TableBody>
                                            </Table>
                                            </TableContainer>
                                            <Box ml={1}>
                                                <CheckCircleIcon onClick={() => {
                                                        const liftSets = props.weighted ? 
                                                            { weighted: [{reps: Number(repsInput), weightLb: Number(weightLbInput)}] } :
                                                            { unWeighted:  [{reps: Number(repsInput)}] };
                                                        invoke("add_set", 
                                                            {
                                                                // liftName: "RDL", 
                                                                exerciseId: props.exerciseId,
                                                                // liftSets: { weighted: [{reps: Number(repsInput), weightLb: Number(weightLbInput)}] }
                                                                liftSets
                                                            })
                                                            .then(() => {props.liftUpdatedCallback(); resetFields()})
                                                            .catch((err) => console.log("Error from add_set:", err))}
                                                        } />
                                            </Box>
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