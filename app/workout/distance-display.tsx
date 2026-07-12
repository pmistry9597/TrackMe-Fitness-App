import { Box, Card, TextField, Typography, useTheme } from "@mui/material";
import CheckIcon from '@mui/icons-material/Check';
import CloseIcon from '@mui/icons-material/Close';
import EditIcon from '@mui/icons-material/Edit';
import { useEffect, useMemo, useState } from "react";
import { UUID } from "crypto";
import { invoke } from '@tauri-apps/api/core';

export type DistanceDisplayProps = {
    sessionId: UUID,
    distance: number|null,
    infoUpdatedCallback: () => void,
};

export default function DistanceDisplay(props: DistanceDisplayProps) {
    const theme = useTheme();
    const [editActive, setEditActive] = useState(false);
    const appSecondary = theme.palette.appSecondary.main;

    const [distanceEditInput, setDistanceEditInput] = useState("");
    function resetDistance() {
        if (props.distance == null) {
            setDistanceEditInput("0.0");
        } else {
            setDistanceEditInput(String(props.distance));
        }
    }
    useEffect(() => {
        resetDistance()
    }, [props.distance])

    const isActive = true;
    const activeCardSx = useMemo(() => isActive ? {background: `rgba(0,0,0,0.8)`, } : {}, [isActive]);
    return <Card sx={{...activeCardSx, pt: 2, pl: 3, pr: 3, pb: 6, borderRadius: "20px", width: "100%"}}>
                <Box display="grid" gridTemplateColumns={"3fr 5fr"}>
                <Box gridColumn="span 2">
                    <Typography variant="subtitle1">Distance</Typography>
                </Box>

                <Box flexGrow={3} position="relative" height="100%" display="flex" flexDirection="column">
                    <Box height="1em" />
                    <Box display="flex" flexDirection="row" alignItems="center">
                        <Box 
                                        onClick={() => {
                                            setEditActive((prev) => !prev);
                                            resetDistance();
                                        }} 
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
                                <CheckIcon 
                                    onClick={() => {
                                        invoke("update_distance", {
                                            sessionId: props.sessionId,
                                            newDistance: Number(distanceEditInput),
                                        })
                                        .then(() => {
                                            props.infoUpdatedCallback();
                                            setEditActive(false);})  
                                        .catch(err => console.log(`Error from update_set: ${err}`))
                                    }}
                                    />
                            </Box>
                        </Box>
                    </Box>
                </Box>

                <Box display="flex" justifyContent="center" alignItems="center" flexDirection="column">
                    <Card sx={{bgcolor: "rgba(0,0,0,0.8)", p: 2, display: "flex", flexDirection: "row", justifyContent: "center", width: "150px"}}>
                        {editActive ? 
                            <TextField 
                                        value={distanceEditInput} 
                                        onChange={(event) => setDistanceEditInput((_prev) => {
                                            return event.target.value;
                                        })} 
                                        sx={{}} slotProps={{htmlInput: {sx: (theme) => ({ ...theme.typography.body1, textAlign: "center", p: "1px" })}}} 
                                        id="standard-basic" variant="standard" />
                            : <Typography variant="body1" sx={{p: "2px"}}>{distanceEditInput}</Typography>
                        }
                    </Card>
                </Box>

                </Box>
            </Card>
}