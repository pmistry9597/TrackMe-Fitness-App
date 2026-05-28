import { Box, Collapse, Fab, List, ListItem, ListItemButton, ListItemText, Paper, Typography } from "@mui/material";
import CloseIcon from '@mui/icons-material/Close';
import { ExpandLess, ExpandMore } from "@mui/icons-material";
import { invoke } from '@tauri-apps/api/core';
import { useState } from "react";

export interface SelectWorkoutProps {
    closeBackdropCallback: () => void,
    liftUpdatedCallback: () => void,
}

interface LiftSet {
    reps: number,
    weightLb?: number,
}

interface LiftInfoInput {
    name: string,
    sets: {weighted?: LiftSet[] ; unWeighted?: LiftSet[]},
    active: boolean,
}

export function SelectWorkout(props: SelectWorkoutProps) {
    // Make more robust nested system here:
    const [upperOpen, setUpperOpen] = useState(false);
    const [lowerOpen, setLowerOpen] = useState(false);

    return <Box sx={{width: "80%"}}>
        <Box sx={{pl: 3, pb: 1}}>
            <Typography variant="h5">
                What's next for you?
            </Typography>
        </Box>
        <List>
            <ListItem>
                <ListItemButton onClick={() => setUpperOpen(prev => !prev)}>
                    <ListItemText primary="Upper Body" />
                    {upperOpen ? <ExpandLess /> : <ExpandMore />}
                </ListItemButton>
            </ListItem>
            {/* <Collapse in={upperOpen} timeout="auto" unmountOnExit>
                <List sx={{pl: 4}}>
                    <ListItem>
                        <ListItemButton>
                            <ListItemText primary="Pull ups" />
                        </ListItemButton>
                    </ListItem>
                    <ListItem>
                        <ListItemButton>
                            <ListItemText primary="Dips" />
                        </ListItemButton>
                    </ListItem>
                    <ListItem>
                        <ListItemButton>
                            <ListItemText primary="Incline DB press" />
                        </ListItemButton>
                    </ListItem>
                </List>
            </Collapse> */}
            
            <ListItem>
                <ListItemButton onClick={() => setLowerOpen(prev => !prev)}>
                    <ListItemText primary="Lower Body" />
                    {lowerOpen ? <ExpandLess /> : <ExpandMore />}
                </ListItemButton>
            </ListItem>
            {/* <Collapse in={lowerOpen} timeout="auto" unmountOnExit>
                <List sx={{pl: 4}}>
                    <ListItem>
                        <ListItemButton
                            onClick={() => {
                                const liftInfoInput: LiftInfoInput = {
                                    name: "Front squat",
                                    sets: { weighted: [] },
                                    active: true,
                                };
                                invoke("add_lift", {
                                    input: liftInfoInput
                                })
                                .then(() => {
                                    props.liftUpdatedCallback();
                                    props.closeBackdropCallback();
                                })
                                .catch(err => console.log(`Error from add_lift: ${err}`));
                            }}
                            >
                            <ListItemText primary="Front squat" />
                        </ListItemButton>
                    </ListItem>
                </List>
            </Collapse> */}
        </List>
        <Box display="flex" flexDirection="row" justifyContent="end">
            <Fab onClick={props.closeBackdropCallback}>
                <CloseIcon />
            </Fab>
        </Box>
    </Box>
}