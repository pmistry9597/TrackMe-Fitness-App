import { useTheme } from "@mui/material";
import { BarChart } from "@mui/x-charts";

export default function WeekActivityChart() {
    const theme = useTheme();
    const bjjColor = theme.palette.bjj.main;
    const runningColor = theme.palette.running.main;
    const liftingColor = theme.palette.lifting.main;
    
    return <BarChart 
        xAxis={[{ 
            data: ["S", "M", "T", "W", "Th", "F", "Sa"], 
            id: 'axis1', 
            barGapRatio: -1,
            categoryGapRatio: 0.3,
            tickLabelStyle: {
                transform: "translate(0px, 20px)"
            },
            scaleType: "band", 
            disableLine: true, 
            disableTicks: true }]}
        yAxis={[{
            disableLine: true, 
            disableTicks: true,
            position: "none",
        }]}
        height={200}
        borderRadius={10}
        slotProps={{
            legend: {
                
            }
        }}
        margin={{top: 0}}
        series={[
            { // Background placeholder
                data: [3,3,3,3,3,3,3],
                color: "rgba(200,200,200,0.1)",
            },
            {
                id: 'series-1',
                data: [1, 0, 0, 0, 1, 0, 1],
                label: 'Running',
                color: runningColor,
                stack: 'total',
                highlightScope: {
                    highlight: 'item',
                },
                
            },
            {
                id: 'series-2',
                data: [0, 1, 0, 1, 1, 0, 0],
                label: 'Lifting',
                color: liftingColor,
                stack: 'total',
                highlightScope: {
                    highlight: 'item',
                },
                
            },
            {
                id: 'series-3',
                data: [1, 0, 0, 1, 0, 0, 0],
                label: 'BJJ',
                color: bjjColor,
                stack: 'total',
                highlightScope: {
                    highlight: 'item',
                },
                
            },
            // },
            // {
            // id: 'series-2',
            // data: [4, 3, 1, 5, 8],
            // label: 'B',
            // stack: 'total',
            // highlightScope: {
            //     highlight: 'item',
            // },
            // },
            // {
            // id: 'series-3',
            // data: [4, 2, 5, 4, 1],
            // label: 'C',
            // highlightScope: {
            //     highlight: 'item',
            // },
            ]}
        />
}