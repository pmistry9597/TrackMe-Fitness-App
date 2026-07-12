import { Accordion, AccordionDetails, AccordionSummary, Box, Fab, Paper, SwipeableDrawer, Table, TableBody, TableCell, TableContainer, TableRow, TextField, Typography } from "@mui/material"
import ExpandMoreIcon from '@mui/icons-material/ExpandMore';
import ChevronLeftIcon from '@mui/icons-material/ChevronLeft';
import ChevronRightIcon from '@mui/icons-material/ChevronRight';
import dayjs, { Dayjs } from "dayjs";
import { LineChart, LineSeries } from "@mui/x-charts";
import { UUID } from "crypto";
import { useEffect, useMemo, useState } from "react";
import { LiftChartInfo, LiftInstanceInfo, LiftTrendUIInfo } from "@/types/core_types";
import { invoke } from '@tauri-apps/api/core';

export type TrendsDisplayProps = {
    isOpen: boolean,
    setOpen: (newOpen: boolean) => void,
    liftTypeId: UUID,
    startTime: Dayjs,
};

export default function TrendsDisplay(props: TrendsDisplayProps) {
    const [liftTrendInfo, setLiftTrendInfo] = useState<LiftTrendUIInfo>(
        { 
            name: "",
        }
    );
    // const [sessionDatetime, setSessionDatetime] = useState<Date|null>(null);
    useEffect(() => {
        async function load() {
            let data = await invoke<LiftTrendUIInfo>('get_lift_trend_info', {
                liftTypeId: props.liftTypeId,
            })
                .catch((err) => console.log(`Error from rust core: ${err}`));
            if (data != null) {
                setLiftTrendInfo(data);
            }

            // console.log("Lift trend info:", data)
        }
        load();
    }, []) 

    const [liftInstanceInfo, setLiftInstanceInfo] = useState<LiftInstanceInfo|null>(null);
    useEffect(() => {
        async function load() {
            let data = await invoke<LiftInstanceInfo>('get_lift_instance_before_time', {
                // exerciseId: liftTrendInfo.liftInstanceMetaInfo?.exerciseId,
                liftTypeId: props.liftTypeId,
                time3339: props.startTime, // Start time of the current session is used to find last instance of lift before this one

            })
                .catch((err) => console.log(`Error from rust core: ${err}`));
            if (data != null || data === null) {
                setLiftInstanceInfo(data);
            }

            // console.log("Lift instance:", data)
        }
        load();
    }, [liftTrendInfo, props.startTime])
    const sessionStartTime = useMemo(() => {
        return dayjs(liftInstanceInfo?.content?.sessionDatetime);
    }, [liftInstanceInfo]);

    const [liftChartInfo, setLiftChartInfo] = useState<LiftChartInfo|null>(null);
    useEffect(() => {
        async function load() {
            let data = await invoke<LiftChartInfo>('get_chart_data', {
                // exerciseId: liftTrendInfo.liftInstanceMetaInfo?.exerciseId,
                liftTypeId: props.liftTypeId,
            })
                .catch((err) => console.log(`Error from rust core: ${err}`));
            if (data != null || data === null) {
                setLiftChartInfo(data);
            }

            // console.log("Lift chart:", data)
            // console.log("min and maxes:", liftChartInfo?.minRfc3339, dayjs(liftChartInfo?.maxRfc3339))
        }
        load();
    }, [props.liftTypeId])
    const series = useMemo(() => {
        const arr = [];
        if (liftChartInfo?.repsData != null) {
            arr.push({ data: liftChartInfo?.repsData, label: "Avg Reps", yAxisId: "repsAxisId", curve: "natural", color: "red" },);
        }
        if (liftChartInfo?.weightData != null) {
            arr.push({ data: liftChartInfo?.weightData, label: "Max Weight", yAxisId: "weightAxisId", curve: "natural", color: "blue" });
        }
        return arr;
    }, [liftChartInfo]);
    const xData = useMemo(() => {
        return liftChartInfo?.xData.map((rfc3339) => new Date(rfc3339))
    }, [liftChartInfo])
    const minTime = useMemo(() => {
        if (liftChartInfo?.minRfc3339 != null)
            return dayjs(liftChartInfo?.minRfc3339);
    }, [liftChartInfo]);
    const maxTime = useMemo(() => {
        if (liftChartInfo?.maxRfc3339 != null)
            return dayjs(liftChartInfo?.maxRfc3339);
    }, [liftChartInfo]);

    return <SwipeableDrawer
        anchor="bottom"
        open={props.isOpen}
        onClose={(synEvent) => {
            props.setOpen(false);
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
            width="100dvw"
        >
            <Box flexDirection="row" display="flex" alignItems="center" justifyContent="center" p={1} >
                <Typography variant="h5" ml={1}>
                    { liftTrendInfo.name }
                </Typography>
            </Box>

            <Accordion
                sx={{
                    width: "100%",
                }}
            >
                <AccordionSummary
                    expandIcon={<ExpandMoreIcon />}
                >
                    <Typography
                        variant="body1"
                    >
                        Previous Lifts
                    </Typography>
                </AccordionSummary>
                <AccordionDetails>
                    <Box
                        display="flex"
                        flexDirection="row"
                        justifyContent="center"
                        alignItems="center"
                    >   
                    <Box
                        display="flex"
                        justifyContent="center"
                        alignItems="center"
                        // p={3}
                        width="50px"
                    >
                        {liftInstanceInfo?.hasPrev ? 
                        <Fab
                            onClick={() => {
                                invoke<LiftInstanceInfo>('get_lift_instance_before_time', {
                                    // exerciseId: liftTrendInfo.liftInstanceMetaInfo?.exerciseId,
                                    liftTypeId: props.liftTypeId,
                                    time3339: liftInstanceInfo.content?.sessionDatetime ?? props.startTime, // Start time of the current session is used to find last instance of lift before this one

                                })
                                    .then((data) => {
                                        if (data != null || data === null) {
                                            setLiftInstanceInfo(data);
                                        }
                                    })
                                    .catch((err) => console.log(`Error from rust core: ${err}`));
                            }}
                        ><ChevronLeftIcon
                            sx={{
                                scale: 1.3,
                            }}
                        /></Fab> : <></>}
                    </Box>
                        {(liftInstanceInfo?.content === null) ? <Box 
                            width="60%"
                            display="flex"
                            justifyContent="center"
                            alignItems="center"
                            flexDirection="column"
                        >
                           <Box> <Typography>Nothing here!</Typography> </Box>
                        </Box> : <></>}
                        <Box
                            width="60%"
                            display={(liftInstanceInfo?.content != null) ? "flex" : "none"}
                            justifyContent="center"
                            alignItems="center"
                            flexDirection="column"
                        >
                            <TextField
                                label="Start Time"
                                // value={ dayjs(liftTrendInfo.liftInstanceMetaInfo?.sessionDatetime).format('MMMM DD, hh:mm A') }
                                value={sessionStartTime.format('MMMM DD, hh:mm A')}
                                slotProps={{
                                    htmlInput: {
                                    readOnly: true,
                                    },
                                }}
                                size="small"
                            />
                        <TableContainer component={Paper} sx={{}}>
                            <Table size="small" sx={{border: "none", "& *" : {borderBottom: "None"}}}>
                                <TableBody>
                                    { liftInstanceInfo?.content?.liftSets.map((set, i) => {
                                        return <TableRow key={`trends_display_component_${liftTrendInfo.name}_liftset_${i}`}>
                                            <TableCell align="center" sx={{ display: "flex", flexDirection: "row", justifyContent: "center"}}>
                                                <Typography variant="body2" sx={{p: "1px"}}>{ set.reps }</Typography>
                                            </TableCell>
                                            { // Weighted reps section
                                                liftInstanceInfo.content?.weighted ? <>
                                                    <TableCell padding="none" align="center" sx={{pb: 0}}>
                                                        <Typography variant="body2">x</Typography>
                                                    </TableCell>
                                                    <TableCell align="center" sx={{ textWrap: "nowrap", display: "flex", alignItems: "center", justifyContent: "center"}}>
                                                        <Typography variant="body2" sx={{p: "1px"}}>{ set.weightLb }</Typography>
                                                        <Typography variant="body2">lb</Typography>
                                                    </TableCell>
                                                </> : <></>
                                            }
                                        </TableRow>
                                    }) }
                                    
                                </TableBody>
                            </Table>
                        </TableContainer>
                        </Box>
                        <Box
                            display="flex"
                            justifyContent="center"
                            alignItems="center"
                            // p={3}
                            width="50px"
                        >
                            {liftInstanceInfo?.hasNext ? 
                            
                            <Fab
                                onClick={() => {
                                    invoke<LiftInstanceInfo>('get_lift_instance_after_time', {
                                        // exerciseId: liftTrendInfo.liftInstanceMetaInfo?.exerciseId,
                                        liftTypeId: props.liftTypeId,
                                        time3339: liftInstanceInfo.content?.sessionDatetime ?? props.startTime, // Start time of the current session is used to find last instance of lift before this one

                                    })
                                        .then((data) => {
                                            if (data != null || data === null) {
                                                setLiftInstanceInfo(data);
                                            }
                                        })
                                        .catch((err) => console.log(`Error from rust core: ${err}`));
                                }}
                            ><ChevronRightIcon 
                                sx={{
                                    scale: 1.3,
                                }}
                            /></Fab> : <></>}
                        </Box>
                    </Box>
                </AccordionDetails>
            </Accordion>
            
            { (liftChartInfo != null) ? 
            <Accordion
                sx={{
                    width: "100%",
                }}
            >
                <AccordionSummary
                    expandIcon={<ExpandMoreIcon />}
                >
                    <Typography
                        variant="body1"
                    >
                        Trends
                    </Typography>
                </AccordionSummary>
                
                <AccordionDetails>
                    <LineChart
                        sx={{
                            '& .MuiLineElement-root': {
                                strokeWidth: 4, // Increases the line thickness
                                shapeRendering: 'geometricPrecision',
                                strokeLinecap: 'round',
                                strokeLinejoin: 'round',
                            },
                        }}
                        xAxis={[
                            {
                                scaleType: "time",
                                data: xData,
                                valueFormatter: (date) => date.toLocaleDateString('en-US', { month: 'short', day: '2-digit' }),
                                tickNumber: 3,
                                min: minTime,
                                max: maxTime,
                                // min: new Date()
                            }
                        ]}
                        yAxis={[
                            { id: "repsAxisId" },
                            { id: "weightAxisId", position: "right" },
                        ]}
                        series={series as LineSeries[]}
                    />
                </AccordionDetails>
            </Accordion> : <></>
            }

        </Box>
    </SwipeableDrawer>
}