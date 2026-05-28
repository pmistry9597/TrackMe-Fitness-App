import { Box, Collapse, Fab, List, ListItem, ListItemButton, ListItemText, Paper, Slide, Typography } from "@mui/material";
import CloseIcon from '@mui/icons-material/Close';
import ChevronRightIcon from '@mui/icons-material/ChevronRight';
import ArrowBackIcon from '@mui/icons-material/ArrowBack';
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
    const categories = ["Upper body", "Lower body"];
    const otherList = ["Lance", "MJ", "Nguyen", "Sicily", "Boison"];

    // State for menu navigation.
    const [hierarchyHistory, setHierarchyHistory] = useState(["categories"]);
    function isCurrent(query: string) { return query === hierarchyHistory.at(-1) }
    // function setCurrentDisplay(current: string) { setHierarchyHistory(prev => prev.concat([current])) }
    const [forward, setForward] = useState(true);

    // Called by components to navigate menu.
    function goBackward() {
        hierarchyHistory.pop();
        setForward(false);
    }
    function goForward(newCurrent: string) {
        setHierarchyHistory(prev => prev.concat([newCurrent]));
        setForward(true);
    }
    // Direction for Slide component, changes whether we're going forward or backward
    function slideDirection(query: string) { return (isCurrent(query) === forward)? "left" : "right"; }

    return <Box sx={{width: "80%"}} display="flex" flexDirection="column">
        <Box sx={{pl: 3, pb: 1}}>
            <Typography variant="h5">
                What's next for you?
            </Typography>
        </Box>
        {/* <List> */}
        <Box position="relative" width="100%" minHeight="15em" sx={{overflowY: "auto"}}>
            <Box position="absolute" width="100%">
                <Slide direction={slideDirection("categories")} in={isCurrent("categories")} mountOnEnter unmountOnExit>
                    <List>
                        {categories.map(cat => <ListItem key={`select_workout_categories_${cat}`}>
                                <ListItemButton onClick={() => goForward("otherList")}>
                                    <ListItemText primary={cat} />
                                    <ChevronRightIcon />
                                </ListItemButton>
                            </ListItem>)
                        }
                    </List> 
                </Slide>
            </Box>
            <Box position="absolute" width="100%">
                <Slide direction={slideDirection("otherList")} in={isCurrent("otherList")} mountOnEnter unmountOnExit>
                    <List>
                        {otherList.map(cat => <ListItem key={`select_workout_otherlist_${cat}`}>
                                <ListItemButton>
                                    <ListItemText primary={cat} />
                                    {/* <ChevronRightIcon /> */}
                                </ListItemButton>
                            </ListItem>)
                        }
                    </List> 
                </Slide>
            </Box>
        </Box>
            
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
            </Collapse>
             */}
        <Box display="flex" flexDirection="row" justifyContent="space-between" mt={5}>
            <Fab onClick={goBackward} sx={{visibility: (hierarchyHistory.length > 1) ? "visible" : "hidden"}}>
                <ArrowBackIcon />
            </Fab>
            <Fab onClick={props.closeBackdropCallback}>
                <CloseIcon />
            </Fab>
        </Box>
    </Box>
}