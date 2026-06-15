"use client"
import { Box } from "@mui/material";
import MaterialCalendar from "./calendar";

export default function Home() {
    return <Box sx={{width: '100%', height: "100vh", zIndex: 100, 
                padding: "20px", 
                display: "flex", flexDirection: "column", alignItems: "center"}}>
        <MaterialCalendar events={[]} />
    </Box>
}