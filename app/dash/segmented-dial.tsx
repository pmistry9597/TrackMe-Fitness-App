import { useTheme } from "@mui/material";
import { PieChart, PieValueType } from "@mui/x-charts";
import { useMemo } from "react";

export type SegmentedDialProps = {
    runningValue: number,
    liftingValue: number,
};

export default function SegmentedDial(props: SegmentedDialProps) {
    const theme = useTheme();
    const emptyFillColor = "rgba(255,255,255,0.2)"
    const totalValue = 100;
    const data: PieValueType[] = useMemo(() => [
            { id: 0, value: props.runningValue, label: 'Running', color: theme.palette.running.main },
            // { id: 1, value: 1, label: 'BJJ', color: theme.palette.bjj.main },
            { id: 2, value: props.liftingValue, label: 'Lifting', color: theme.palette.lifting.main },
        ], []);
    const epsilon = 1;
    const filledValue = data.reduce((acc, item) => item.value + acc, 0) + epsilon;
    const remainValue = totalValue - filledValue - epsilon;
    const startAngle = -200;
    const endAngle = 360.0 / totalValue * filledValue + startAngle;

    return <PieChart
                series={[
                    // {
                    //     data: [
                    //         {value: filledValue, color: "transparent"}, /// should not be visible
                    //         {value: remainValue, color: emptyFillColor} // empty area
                    //     ],
                    //     innerRadius: 30,
                    //     outerRadius: 65,
                    //     paddingAngle: 0,
                    //     cornerRadius: 5,
                    //     startAngle: startAngle - epsilon,
                    //     // endAngle: 90,
                    // },
                    {
                        data,
                        innerRadius: 30,
                        outerRadius: 90,
                        paddingAngle: 1,
                        cornerRadius: 5,
                        // startAngle,
                        // endAngle,
                        // cx: 150,
                        // cy: 150,
                        arcLabelRadius: 130, 
                        arcLabel: (item) => `${item.label}`,
                    },
                ]}
                hideLegend={true}
                height={320}
                margin={{top: 50, left: 0, right: 0, bottom: 10}}
                sx={{
                    "& .MuiPieArc-root": {
                    stroke: 'none',
                    },
                }}
                />
}