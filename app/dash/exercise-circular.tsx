import { Box, CircularProgress, CircularProgressProps, Typography } from "@mui/material";
import { CSSProperties } from "@mui/material/styles";
import { ReactNode } from "react";

export type ExerciseCircularProps = {
    label: string,
    color: CircularProgressProps['color'],
    value: number,
    labelValue: number,
    icon: ReactNode,
    style: CSSProperties,
};

export default function ExerciseCircular(props: ExerciseCircularProps) {
    return <Box sx={{flexDirection: "column", alignItems: "center", justifyContent: "center"}}>
                <Box sx={{position: "relative", display:"flex", flexDirection: "row", alignItems: "center", justifyContent: "center"}}>
                    <CircularProgress
                        enableTrackSlot
                        variant="determinate"
                        color={props.color}
                        value={props.value}
                        size={100}
                        // sx={{transform: "rotate(0.5turn)"}}
                        // sx={props.sx}
                        style={props.style}
                        />
                    <Box sx={{position: "absolute", 
                        right: 0, top: 0, 
                        width: "100%", height: "100%",
                        display: "flex", justifyContent: "center", alignItems: "center",
                        }}>
                            {/* <Typography variant="h4">25</Typography> */}
                            {/* <DirectionsRunIcon sx={{scale: 1.5}} /> */}
                            {props.icon}
                    </Box>
                </Box>
                <Box sx={{paddingTop: "10px", display: "flex", flexDirection: "column", alignItems: "center", justifyContent: "center"}}>
                    <Typography variant="h4">{props.labelValue}</Typography>
                    {/* <DirectionsRunIcon sx={{scale: 1.5}} /> */}
                    <Typography variant="subtitle1" fontSize={20}>{props.label}</Typography>
                </Box>
            </Box>
}