import { Box, Button, Card, Chip, Fab, SwipeableDrawer, TextField, Typography } from "@mui/material";
import DeleteIcon from '@mui/icons-material/Delete';
import dayjs from "dayjs";
import { UUID } from "crypto";
import { SessionCalendarEvent } from "@/types/core_types";
import { useMemo } from "react";
import { invoke } from '@tauri-apps/api/core';

export type InfoDrawerProps = {
    selectedEvent: SessionCalendarEvent|null,
    setSelectedEvent: (event: SessionCalendarEvent|null) => void,
    setViewingSessionId: (sessionId: UUID) => void,
    triggerUpdate: () => void,
};

export default function InfoDrawer(props: InfoDrawerProps) {
    const titleToColorMap: Record<string, "running" | "lifting" | "bjj"> = useMemo(() => {
        return {
            "Run" : "running",
            "Lift" : "lifting",
            "BJJ" : "bjj",
        }
    }, []);
    const color = useMemo(() => {
        if (props.selectedEvent !== null) {
            return titleToColorMap[props.selectedEvent?.title];
        }
    }, [props.selectedEvent?.title])

    return <SwipeableDrawer
        anchor="bottom"
        open={props.selectedEvent !== null}
        onClose={(synEvent) => {
            props.setSelectedEvent(null)
        }}
        onOpen={(synEvent) => {
            // props.setOpen(true)
        }}

        sx={{
            '& .MuiBackdrop-root': {
                position: "absolute",
                bottom: "10vh",
            },
            '& .MuiDrawer-paper': {
                position: "absolute",
                bottom: "10vh",
            },
            zIndex: 100,
        }}
    >
        <Box p={1} pb={2} 
            display="flex"
            flexDirection="column"
            alignItems="center"
        >
            <Box flexDirection="row" display="flex" alignItems="center" justifyContent="center">
                <Chip label={props.selectedEvent?.title} color={color} size="medium" sx={{
                    '& .MuiChip-label': { fontSize: '1.2rem' }
                }}/>
                <Typography variant="h5" ml={1}>
                    Summary
                </Typography>
            </Box>
            
            <Box
                display="flex"
                flexDirection="row" 
                width="100%"
                mt={1}   
                ml={2}
                mr={2}        
            >
                <Card sx={{mt: 1, 
                    padding: "10px",
                    borderRadius: "20px",
                    display: "flex",
                    justifyContent: "center",
                }}>
                    <TextField
                        label="Start"
                        value={ dayjs(props.selectedEvent?.start).format('MMMM DD, hh:mm A') }
                        slotProps={{
                            htmlInput: {
                            readOnly: true,
                            },
                        }}
                        size="small"
                    />
                    <TextField
                        label="End"
                        value={ dayjs(props.selectedEvent?.end).format('MMMM DD, hh:mm A') }
                        slotProps={{
                            htmlInput: {
                            readOnly: true,
                            },
                        }}
                        size="small"
                    />
                </Card>
            </Box>

            {
                renderStats(props)
            }

            <Box>
                <Fab
                    sx={{
                        mr: 2,
                    }}
                    color="error"
                    onClick={() => {
                        invoke("remove_session", {
                            sessionId: props.selectedEvent?.sessionId,
                        })
                            .then(() => {
                                props.setSelectedEvent(null);
                                props.triggerUpdate();
                            })
                            .catch(err => console.log(`Error from rust core: ${err}`));
                    }}
                >
                    <DeleteIcon />
                </Fab>
                <Button 
                    variant="contained" 
                    color={color}
                    onClick={() => {
                        if (props.selectedEvent !== null) {
                            props.setViewingSessionId(props.selectedEvent?.sessionId);
                        }
                    }}
                >
                    View Workout</Button>
            </Box>

        </Box>
    </SwipeableDrawer>
}

function renderStats(props: InfoDrawerProps) {
    if (props.selectedEvent === null || props.selectedEvent === undefined) {
        return <></>
    }
    else if (props.selectedEvent.sessionEventType.lift !== undefined) {
        return <Box 
                    display="grid" 
                    gridTemplateColumns="repeat(2, 1fr)" 
                    gap="2px" 
                    gridAutoFlow="column"
                    gridAutoColumns="minmax(150px, 1fr)"
                    justifyItems="center"
                    alignItems="center"
                    mt={1}
                    mb={2}
                >
                    <Box>
                        <Card>
                        <Box p={3} display="flex" flexDirection="row" alignItems="center" justifyContent="center">
                            <Typography variant="h6" p={1}>
                                { props.selectedEvent?.sessionEventType.lift?.liftCount }
                            </Typography>
                            <Typography variant="body2">
                                Lifts Performed
                            </Typography>
                        </Box>
                        </Card>
                        <Card sx={{mt: 1}}>
                        <Box p={3} display="flex" flexDirection="row" alignItems="center" justifyContent="center">
                            <Typography variant="h6" p={1}>
                                { props.selectedEvent?.sessionEventType.lift?.setCount }
                            </Typography>
                            <Typography variant="body2">
                                Sets Finished
                            </Typography>
                        </Box>
                        </Card>
                    </Box>

                    <Card>
                    <Box p={3} 
                        display="flex" 
                        flexDirection="column" 
                        alignItems="center" 
                        justifyContent="center"
                        minWidth="100%"
                    >
                        <Typography variant="body1">
                            Areas worked
                        </Typography>
                        <Box
                            display="flex"
                            flexDirection="row"
                            flexWrap="wrap"
                        >
                            {
                                props.selectedEvent?.sessionEventType.lift?.categoryNames.map((cat: string, i: number) => <Chip key={`lift_cat_chip-${i}`} label={cat} />)
                            }
                        </Box>
                    </Box>
                    </Card>

                </Box>
    } else if (props.selectedEvent.sessionEventType.run !== undefined) {
        return <Box 
                    display="grid" 
                    gridTemplateColumns="repeat(2, 1fr)" 
                    gap="2px" 
                    gridAutoFlow="column"
                    gridAutoColumns="minmax(150px, 1fr)"
                    justifyItems="center"
                    alignItems="center"
                    mt={1}
                    mb={2}
                >
                
                { 
                    (props.selectedEvent?.sessionEventType.run?.distance !== null) ?
                        <>
                        <Card sx={{mt: 1}}>
                            <Box p={3} display="flex" flexDirection="row" alignItems="center" justifyContent="center">
                                <Typography variant="h6" p={1}>
                                    {props.selectedEvent?.sessionEventType.run?.distance}
                                </Typography> 
                                <Typography variant="body2">
                                    km covered
                                </Typography>
                            </Box> 
                        </Card>
                        </>
                        : <></>
                }
        </Box>
    }
}