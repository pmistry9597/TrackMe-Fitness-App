"use client"
import { createTheme, CssBaseline, ThemeProvider } from "@mui/material";
import { ReactNode } from "react";

const theme = createTheme({
    palette: {
        mode: "dark",
        running: { main: "#c84670", contrastText: '#fff', },
        bjj: { main: "#c7de4c", contrastText: '#fff', },
        lifting: { main: "#93a8e1", contrastText: '#fff', },
        appSecondary: { main: "#f500d7" },
    },
    components: {
        MuiCard: {
            styleOverrides: {
                root: {
                    borderRadius: "10px",
                }
            }
        }
    }
});

export default function ThemeWrap({ children }: { children: ReactNode }) {
    // console.log("Background colors: ", theme.palette.background.default, theme.palette.background.paper)
    return (
        <ThemeProvider theme={theme}>
            <CssBaseline />
            {children}
        </ThemeProvider>
    )
}