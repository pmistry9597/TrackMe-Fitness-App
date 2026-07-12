import { Box, Card, Paper, Stack, Typography } from "@mui/material";
import DirectionsRunIcon from '@mui/icons-material/DirectionsRun';
import FitnessCenterIcon from '@mui/icons-material/FitnessCenter';
import { View } from "react-big-calendar";
import { useEffect, useState } from "react";
import { CalendarReviewInfo } from "@/types/core_types";
import { invoke } from '@tauri-apps/api/core';

export type CalendarPeriodReviewProps = {
    updateFlag: boolean,
    view: View,
    currentDate: Date,
};

export default function CalendarPeriodReview(props: CalendarPeriodReviewProps) {
    const [calendarReviewInfo, setCalendarReviewInfo] = useState<CalendarReviewInfo>({
        runDistance: 0,
        runSessions: 0,
        totalLifts: 0,
        liftSessions: 0,
    });

    useEffect(() => {
        async function load() {
            let data: CalendarReviewInfo = await invoke<CalendarReviewInfo>('get_calendar_review', {
                calendarView: props.view,
                selectedDate3339: props.currentDate.toISOString()
            })
                .catch((err) => console.log(`Error from rust core: ${err}`)) as CalendarReviewInfo;
            setCalendarReviewInfo(data);
        }
        load();
    }, [props.view, props.currentDate, props.updateFlag])

    return <Box
                width="100%"
                mt={1}
                overflow="scroll"
            >
            <Stack
                spacing={1}
                direction="column"
                alignItems="center"
            >
                <Paper sx={{width: "100%", padding: "10px", borderRadius: "100px"}}>
                    <Stack direction="row" justifyContent="center" alignItems="center">
                        <Box>
                        <Typography align="center" color="textPrimary" variant="h6">
                            This { props.view }:
                        </Typography>
                        </Box>
                    </Stack>
                </Paper>

                <Card
                    sx={{
                        width: "100%",
                    }}
                >
                <Stack p={1} spacing={1} width="100%" direction="row" alignItems="center" justifyContent="center">
                    <DirectionsRunIcon
                        sx={{ scale: 1.2 }}
                    />
                    <Stack
                        direction="row"
                        alignItems="center"
                    >
                        <Typography variant="h6" p={1}>
                            { calendarReviewInfo.runDistance }
                        </Typography>
                        <Typography variant="body2">
                            km ran
                        </Typography>
                    </Stack>

                    <Stack
                        direction="row"
                        alignItems="center"
                    >
                        <Typography variant="h6" p={1}>
                            { calendarReviewInfo.runSessions }
                        </Typography>
                        <Typography variant="body2">
                            sessions completed
                        </Typography>
                    </Stack>
                </Stack>
                </Card>

                <Card
                    sx={{
                        width: "100%",
                    }}
                >
                <Stack p={1} spacing={1} width="100%" direction="row" alignItems="center" justifyContent="center">
                    <FitnessCenterIcon
                        sx={{ scale: 1.2 }}
                    />
                    <Stack
                        direction="row"
                        alignItems="center"
                    >
                        <Typography variant="h6" p={1}>
                            { calendarReviewInfo.totalLifts }
                        </Typography>
                        <Typography variant="body2">
                            Total Lifts
                        </Typography>
                    </Stack>

                    <Stack
                        direction="row"
                        alignItems="center"
                    >
                        <Typography variant="h6" p={1}>
                            { calendarReviewInfo.liftSessions }
                        </Typography>
                        <Typography variant="body2">
                            sessions completed
                        </Typography>
                    </Stack>
                </Stack>
                </Card>

                </Stack>
            </Box>
}