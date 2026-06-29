"use client"
import { Box } from "@mui/material";
import MaterialCalendar from "./calendar";
import { invoke } from '@tauri-apps/api/core';
import { useEffect, useState } from "react";
import { UUID } from "crypto";
import { SessionCalendarEvent, SessionUIInfo } from "@/types/core_types";
import InfoDrawer from "./info-drawer";
import LiftSessionComponent from "../workout/lift-session-component";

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

    const [updateFlag, setUpdateFlag] = useState(false);
    function triggerUpdate() {
        setUpdateFlag(before => !before);
    }

    // Kept separate from above as SessionIds will likely change based on current calendar view.
    const [events, setEvents] = useState<SessionCalendarEvent[]>([]);
    const [eventMap, setEventMap] = useState<Record<UUID, number>>({})
    useEffect(() => {
        async function loadOnId(sessionId: UUID) {
            return await invoke('get_session_ui_info', { sessionId })
                    .catch((err) => console.log(`Error from rust core: ${err}`)) as SessionUIInfo;
        }
        async function load() {
            let data: SessionCalendarEvent[] = [];
            for (const sessionId of sessionIds) {
                let info = await loadOnId(sessionId);
                if (info.start !== null && info.end !== null) { // Sometimes session is uninitialized, ie when dates are not established
                    if (info.sessionUiType.lift !== undefined) {
                        // console.log("info:", info)
                        const liftInfo = info.sessionUiType.lift;
                        data.push({
                            title: "Lift",
                            start: new Date(info.start),
                            end: new Date(info.end),
                            sessionId: info.sessionId,
                            
                            sessionEventType: {
                                lift: {
                                    
                                    liftCount: liftInfo?.liftCount,
                                    setCount: liftInfo?.setCount,
                                    categoryNames: liftInfo?.categoryNames,
                                }
                            },
                        });
                    }
                    
                }
            }
            setEvents(data);

            setEventMap(Object.fromEntries(data.map((event, i) => [event.sessionId, i])));
        }
        load();
    }, [sessionIds, updateFlag])

    const [selectedEvent, setSelectedEvent] = useState<SessionCalendarEvent|null>(null);

    // This is set to show a lift session in detail:
    const [viewingSessionId, setViewingSessionId] = useState<UUID|null>(null);
    useEffect(() => {
        async function load() {
            const sessionId = await invoke("get_calendar_session_id")
                .catch(err => console.log(`Error from rust core: ${err}`)) as UUID|null;
            setViewingSessionId(sessionId);

            if (sessionId !== null) {
                setSelectedEvent(events[eventMap[sessionId]]);
            }
        }
        load();
    }, [triggerUpdate])

    return (viewingSessionId === null) ?
            <Box sx={{width: '100%', minHeight: "100vh", zIndex: 100, 
                padding: "20px", 
                display: "flex", flexDirection: "column", alignItems: "center"}}>
                <MaterialCalendar 
                    events={events} 
                    setSelectedEvent={setSelectedEvent}
                />
                    <InfoDrawer
                        selectedEvent={selectedEvent}
                        setSelectedEvent={setSelectedEvent}
                        setViewingSessionId={async (sessionId) => {
                            await invoke("set_calendar_session_id", {
                                sessionId,
                            })
                            .catch(err => console.log(`Error from rust core: ${err}`));
                        
                            triggerUpdate();
                        }}
                />
            </Box>
        :
            <LiftSessionComponent
                closeButtonInfo={{
                    text: "Return to Calendar",
                    onClick: async () => {
                        // setViewingSessionId(null);
                        await invoke("set_calendar_session_id", {
                                sessionId: null,
                            })
                            .catch(err => console.log(`Error from rust core: ${err}`));

                        triggerUpdate();
                    },
                }}
                sessionId={viewingSessionId}
            />
}