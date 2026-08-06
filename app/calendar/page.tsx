"use client"
import { Box } from "@mui/material";

import MaterialCalendar from "./calendar";
import { invoke } from '@tauri-apps/api/core';
import { useEffect, useState } from "react";
import { UUID } from "crypto";
import { SessionCalendarEvent } from "@/types/core_types";
import InfoDrawer from "./info-drawer";
import SessionComponent from "../workout/session-component";
import CalendarPeriodReview from "./calendar-period-review";
import { View, Views } from "react-big-calendar";

export default function Home() {
    const [updateFlag, setUpdateFlag] = useState(false);
    function triggerUpdate() {
        setSessionIds([]);
        setUpdateFlag(before => !before);
    }

    const [sessionIds, setSessionIds] = useState<UUID[]>([]);

    useEffect(() => {
        async function load() {
            let data: UUID[] = await invoke('get_all_session_ids')
                .catch((err) => console.log(`Error from rust core: ${err}`)) as UUID[];
            setSessionIds(data);
        }
        load();
    }, [updateFlag]) 

    // Kept separate from above as SessionIds will likely change based on current calendar view.
    const [events, setEvents] = useState<SessionCalendarEvent[]>([]);
    const [eventMap, setEventMap] = useState<Record<UUID, number>>({})
    useEffect(() => {
        async function loadSessionEventInfo(sessionId: UUID) {
            return await invoke<SessionCalendarEvent>('generate_session_event_info', { sessionId })
                    .catch((err) => console.log(`Error from rust core: ${err}`)) as SessionCalendarEvent;
        }
        async function load() {
            let data: SessionCalendarEvent[] = [];
            for (const sessionId of sessionIds) {
                const sessionEvent = await loadSessionEventInfo(sessionId);
                if (sessionEvent == null) {
                    continue;
                } else {
                    sessionEvent.start = new Date(sessionEvent.start);
                    sessionEvent.end = new Date(sessionEvent.end);
                    data.push(sessionEvent);
                }
            }
            setEvents(data);

            setEventMap(Object.fromEntries(data.map((event, i) => [event.sessionId, i])));
        }
        load();
    }, [sessionIds])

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
                // console.log("Setting new selected event on useEffect for calendar session id from core")
                // console.log("new selected event:", events[eventMap[sessionId]])
                // console.log("event map:", eventMap)
            }
        }
        load();
    }, [events, eventMap])

    const [view, setView] = useState<View>(Views.MONTH);
    const [currentDate, setCurrentDate] = useState(new Date());

    return (viewingSessionId === null) ?
            <Box sx={{width: '100%', minHeight: "100vh", zIndex: 100, 
                padding: "20px", 
                display: "flex", flexDirection: "column", alignItems: "center"}}>
                <MaterialCalendar 
                    height="55dvh"
                    view={view}
                    setView={setView}
                    currentDate={currentDate}
                    setCurrentDate={setCurrentDate}
                    events={events} 
                    setSelectedEvent={setSelectedEvent}
                />
                
                <CalendarPeriodReview
                    updateFlag={updateFlag}
                    view={view}
                    currentDate={currentDate}
                />

                    <InfoDrawer
                        selectedEvent={selectedEvent}
                        setSelectedEvent={setSelectedEvent}
                        triggerUpdate={triggerUpdate}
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
            <SessionComponent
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
                upperInfoUpdatedCallback={triggerUpdate}
            />
}