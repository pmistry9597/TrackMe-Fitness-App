"use client"
import BottomNavigation from '@mui/material/BottomNavigation';
import BottomNavigationAction from '@mui/material/BottomNavigationAction';
import SpeedIcon from '@mui/icons-material/Speed';
import EventIcon from '@mui/icons-material/Event';
import FitnessCenterIcon from '@mui/icons-material/FitnessCenter';
import DirectionsRunIcon from '@mui/icons-material/DirectionsRun';
import AccountCircleIcon from '@mui/icons-material/AccountCircle';
import NavIcon from './nav-icon';
import { Box, SpeedDial, SpeedDialAction, SpeedDialIcon, useTheme } from '@mui/material';
import { useRouter } from 'next/navigation';
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { UUID } from 'crypto';
import { AppRouterInstance } from 'next/dist/shared/lib/app-router-context.shared-runtime';
import { ReactNode, useEffect, useMemo, useState } from 'react';
import { SessionUIInfo } from '@/types/core_types';
import { useSessionTypeName, useTitleToColorMap, useTitleToIconMap } from '@/util/utils';

type SessionAction = {
    title: string, 
    icon: ReactNode, 
    onClick: (activeSession: UUID | null, router: AppRouterInstance) => void,
};

function addSessionInvoke(addSessionType: "lift"|"run", activeSessionId: UUID | null, router: AppRouterInstance) {
    if (activeSessionId === null) {
        async function load() {
        await invoke("add_session", {
                    addSessionType,
                })
                .then(async sessionId => {
                    await invoke("set_active_session", { sessionId });
                    router.push("/workout");
                })
                .catch(err => console.log(`Error from rust core: ${err}`));
        }
        load();
    } else {
        router.push("/workout");
    }
}
const newSessionActions: SessionAction[] = [
    {
        title: "Prior lift session",
        icon: <FitnessCenterIcon />,
        onClick: (activeSessionId, router) => addSessionInvoke("lift", activeSessionId, router),
    },
    {
        title: "Running",
        icon: <DirectionsRunIcon />,
        onClick: (activeSessionId, router) => addSessionInvoke("run", activeSessionId, router),
    },
];

export default function BottomNav() {
    const router = useRouter();
    const [activeSessionId, setActiveSessionId] = useState<UUID | null>(null);

    const theme = useTheme();

    useEffect(() => {
        const unlisten = listen<UUID>("active_session_was_set", event => {
            setActiveSessionId(event.payload);
        });

        return () => {
            unlisten.then(f => f());
        }
    }, [])

    const [sessionUIInfo, setSessionUIInfo] = useState<SessionUIInfo | null>(null);
    useEffect(() => {
        async function load() {
            const data: SessionUIInfo = await invoke('get_session_ui_info', { sessionId: activeSessionId })
                .catch((err) => console.log(`Error from rust core: ${err}`)) as SessionUIInfo;
            setSessionUIInfo(data);
        }
        if (activeSessionId != null) {
            load();
        } else {
            setSessionUIInfo(null);
        }
    }, [activeSessionId])

    const sessionTypeName = useSessionTypeName(sessionUIInfo);
    const titleToColorMap = useTitleToColorMap(theme);

    const dialColor = useMemo(() => {
        return (activeSessionId === null) ? "#0ff" : titleToColorMap[sessionTypeName];
    }, [sessionTypeName]);

    const titleToIconMap = useTitleToIconMap(1.0);

    const bottomDialDistance = (activeSessionId === null) ? 90 : 10;
    const actionSx = {
        borderRadius: "5px",
    };

    return (
        <Box sx={{bgcolor: 'background.paper', width: '100%', zIndex: 10000, padding: "20px", position: 'fixed', bottom: 0, left: 0, right: 0 }}>
            <BottomNavigation sx={{bgcolor: 'background.paper'}}>
                <BottomNavigationAction
                    label="Dashboard"
                    value="dashboard"
                    sx={actionSx}
                    icon={<NavIcon label="Dashboard" icon={<SpeedIcon sx={{scale: 1.0}} />} />}
                    onClick={() => router.push('/')}
                />
                <BottomNavigationAction
                    label="Calendar"
                    value="calendar"
                    sx={actionSx}
                    icon={<NavIcon label="Calendar" icon={<EventIcon sx={{scale: 1.0}} />} />}
                    onClick={() => router.push('/calendar')}
                />
                <BottomNavigationAction
                    label="Settings"
                    value="settings"
                    sx={actionSx}
                    icon={<NavIcon label="Me" icon={<AccountCircleIcon sx={{scale: 1.3, mt: "-3px"}} />} />}
                    onClick={() => router.push('/profile')}
                />
                <BottomNavigationAction 
                    component="div"
                    disableRipple={true}
                    sx={actionSx}
                    icon={
                    <SpeedDial 
                        ariaLabel='Add a new session.'
                        sx={{
                            scale: 1.0,
                            position: "relative",
                            // mb: 2,
                            bottom: bottomDialDistance,

                            "& .MuiFab-primary": {
                                background: "transparent",
                                color: "action.active",
                                boxShadow: `0px 0px 5px 5px ${dialColor}`,
                            },
                        }}
                        icon={(activeSessionId === null) ? <SpeedDialIcon /> : titleToIconMap[sessionTypeName]}
                        onClick={() => {
                            if (activeSessionId !== null) {
                                router.push("/workout")
                            }
                        }}
                    >
                        {(activeSessionId === null) ? newSessionActions.map((action, i) => 
                            <SpeedDialAction 
                                icon={action.icon}
                                key={`session_list_action-${action.title}`}
                                onClick={() => action.onClick(activeSessionId, router)}
                                sx={{
                                    scale: 1.4,
                                    mb: 4,
                                }}
                                slotProps={{
                                    // tooltip: {
                                    //     open: true,
                                    //     title: action.title,
                                    // }
                                }}
                            />
                        ) : []}
                    </SpeedDial>
                    }
                ></BottomNavigationAction>
                </BottomNavigation>
        </Box>
    );
}