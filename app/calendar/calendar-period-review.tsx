import { Box, Card, Paper, Stack, Typography } from "@mui/material";
import DirectionsRunIcon from '@mui/icons-material/DirectionsRun';
import FitnessCenterIcon from '@mui/icons-material/FitnessCenter';
import { View } from "react-big-calendar";

export type CalendarPeriodReviewProps = {
    view: View,
};

export default function CalendarPeriodReview(props: CalendarPeriodReviewProps) {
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
                            15.5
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
                            4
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
                            7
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
                            4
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