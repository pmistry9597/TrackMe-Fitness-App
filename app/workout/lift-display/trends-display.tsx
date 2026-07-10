import { Accordion, AccordionDetails, AccordionSummary, Box, Paper, SwipeableDrawer, Table, TableBody, TableCell, TableContainer, TableRow, TextField, Typography } from "@mui/material"
import ExpandMoreIcon from '@mui/icons-material/ExpandMore';
import ChevronLeftIcon from '@mui/icons-material/ChevronLeft';
import ChevronRightIcon from '@mui/icons-material/ChevronRight';
import dayjs from "dayjs";
import { LineChart } from "@mui/x-charts";
import { scalePoint } from "@mui/x-charts/internals";

export type TrendsDisplayProps = {
    isOpen: boolean,
    setOpen: (newOpen: boolean) => void,
};

// TODO: remove these as this becomes actually state based
const liftName = "Pull ups";
const repsNWeights = [
    [25, 45],
    [45, 66],
    [923, 2340],
];
const myReps = [
    { date: new Date('2026-05-01'), value: 10 },
    { date: new Date('2026-05-15'), value: 15 },
    { date: new Date('2026-06-01'), value: 20 },
    { date: new Date('2026-06-20'), value: 25 },
    { date: new Date('2026-07-01'), value: 30 },
];
const myWeight = [
    { date: new Date('2026-05-01'), value: 45 },
    { date: new Date('2026-05-15'), value: 45 },
    { date: new Date('2026-06-01'), value: 20 },
    { date: new Date('2026-06-20'), value: 25 },
    { date: new Date('2026-07-01'), value: 45 },
];

export default function TrendsDisplay(props: TrendsDisplayProps) {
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
                    { liftName }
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
                        p={3}
                    >
                        <ChevronLeftIcon
                            sx={{
                                scale: 1.3,
                            }}
                        />
                    </Box>
                        <Box
                            width="60%"
                            display="flex"
                            justifyContent="center"
                            alignItems="center"
                            flexDirection="column"
                        >
                            <TextField
                                label="Start Time"
                                value={ dayjs('2022-04-17T15:30').format('MMMM DD, hh:mm A') }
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
                                    { repsNWeights.map((val, i) => {
                                        const [reps, weight] = val;
                                        return <TableRow key={`lift_info_component_${liftName}_liftset_${i}`}>

                                        <TableCell align="center" sx={{ display: "flex", flexDirection: "row", justifyContent: "center"}}>
                                            <Typography variant="body2" sx={{p: "1px"}}>{ reps }</Typography>
                                        </TableCell>
                                        { // Weighted reps section
                                            true ? <>
                                                <TableCell padding="none" align="center" sx={{pb: 0}}>
                                                    <Typography variant="body2">x</Typography>
                                                </TableCell>
                                                <TableCell align="center" sx={{ textWrap: "nowrap", display: "flex", alignItems: "center", justifyContent: "center"}}>
                                                    <Typography variant="body2" sx={{p: "1px"}}>{ weight }</Typography>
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
                            p={3}
                        >
                            <ChevronRightIcon 
                                sx={{
                                    scale: 1.3,
                                }}
                            />
                        </Box>
                    </Box>
                </AccordionDetails>
            </Accordion>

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
                                data: myReps.map(d => d.date),
                                valueFormatter: (date) => date.toLocaleDateString('en-US', { month: 'short' }),
                                tickNumber: 3,
                                min: new Date('2026-05-01'),
                                max: new Date('2026-07-02'),
                            }
                        ]}
                        yAxis={[
                            { id: "repsAxisId" },
                            { id: "weightAxisId", position: "right" },
                        ]}
                        series={[
                            { data: myReps.map(d => d.value), label: "Reps", yAxisId: "repsAxisId", curve: "natural", color: "red" },
                            { data: myWeight.map(d => d.value), label: "Weight", yAxisId: "weightAxisId", curve: "natural", color: "blue" }
                        ]}
                    />
                </AccordionDetails>
            </Accordion>

        </Box>
    </SwipeableDrawer>
}