"use client"
import { Box } from "@mui/material";
import MaterialCalendar, { Event } from "./calendar";
import { invoke } from '@tauri-apps/api/core';
import { useEffect, useState } from "react";
import { UUID } from "crypto";
import { SessionUIInfo } from "@/types/core_types";
import InfoDrawer from "./info-drawer";

export default function Home() {
    const [sessionIds, setSessionIds] = useState<UUID[]>([]);
    useEffect(() => {
        async function load() {
            let data: UUID[] = await invoke('get_all_session_ids')
                .catch((err) => console.log(`Error from rust core: ${err}`)) as UUID[];
            setSessionIds(data);
        }
        load();
    }, []) 

    // Kept separate from above as SessionIds will likely change based on current calendar view.
    const [events, setEvents] = useState<Event[]>([]);
    useEffect(() => {
        async function loadOnId(sessionId: UUID) {
            return await invoke('get_session_ui_info', { sessionId })
                    .catch((err) => console.log(`Error from rust core: ${err}`)) as SessionUIInfo;
        }
        async function load() {
            let data: Event[] = [];
            for (const sessionId of sessionIds) {
                let info = await loadOnId(sessionId);
                if (info.start !== null && info.end !== null) { // Sometimes session is uninitialized, ie when dates are not established
                    data.push({
                    title: "Lift",
                    start: new Date(info.start),
                    end: new Date(info.end),

                    info: {
                        liftCount: info.liftCount,
                        setCount: info.setCount,
                        categoryNames: info.categoryNames,
                    },
                });
                }
            }
            setEvents(data);
        }
        load();
    }, [sessionIds])

    const [selectedEvent, setSelectedEvent] = useState<Event|null>(null);

    return <Box sx={{width: '100%', minHeight: "100vh", zIndex: 100, 
                padding: "20px", 
                display: "flex", flexDirection: "column", alignItems: "center"}}>
        <MaterialCalendar 
            events={events} 
            setSelectedEvent={setSelectedEvent}
        />
        <InfoDrawer
            selectedEvent={selectedEvent}
            setSelectedEvent={setSelectedEvent}
        />
    </Box>
}