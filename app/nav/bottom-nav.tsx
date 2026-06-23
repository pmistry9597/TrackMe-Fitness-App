"use client"
import BottomNavigation from '@mui/material/BottomNavigation';
import BottomNavigationAction from '@mui/material/BottomNavigationAction';
import SpeedIcon from '@mui/icons-material/Speed';
import TuneIcon from '@mui/icons-material/Tune';
import EventIcon from '@mui/icons-material/Event';
import FitnessCenterIcon from '@mui/icons-material/FitnessCenter';
import DirectionsRunIcon from '@mui/icons-material/DirectionsRun';
import NavIcon from './nav-icon';
import { Box, SpeedDial, SpeedDialAction, SpeedDialIcon } from '@mui/material';
import { useRouter } from 'next/navigation';

const newSessionActions = [
    {
        title: "Prior lift session",
        icon: <FitnessCenterIcon />,
    },
    {
        title: "Running",
        icon: <DirectionsRunIcon />,
    },
];

export default function BottomNav() {
    const router = useRouter();

    return (
        <Box sx={{bgcolor: 'background.paper', width: '100%', zIndex: 100, padding: "20px", position: 'fixed', bottom: 0, left: 0, right: 0 }}>
            <BottomNavigation sx={{bgcolor: 'background.paper'}}>
                <BottomNavigationAction
                    label="Dashboard"
                    value="dashboard"
                    icon={<NavIcon label="Dashboard" icon={<SpeedIcon sx={{scale: 1.0}} />} />}
                    onClick={() => router.push('/')}
                />
                <BottomNavigationAction
                    label="Calendar"
                    value="calendar"
                    icon={<NavIcon label="Calendar" icon={<EventIcon sx={{scale: 1.0}} />} />}
                    onClick={() => router.push('/calendar')}
                />
                <BottomNavigationAction
                    label="Settings"
                    value="settings"
                    icon={<NavIcon label="Settings" icon={<TuneIcon sx={{scale: 1.0, mt: "-3px"}} />} />}
                />
                <BottomNavigationAction 
                    component="div"
                    disableRipple={true}
                    icon={
                    <SpeedDial 
                        ariaLabel='Add a new session.'
                        sx={{
                            scale: 1.0,
                            position: "relative",
                            // mb: 2,
                            bottom: 90,

                            "& .MuiFab-primary": {
                                background: "transparent",
                                color: "action.active",
                                boxShadow: "0px 0px 5px 5px #0ff",
                            },
                        }}
                        icon={<SpeedDialIcon />}
                        onClick={() => router.push("/workout")}
                    >
                        {newSessionActions.map((action, i) => 
                            <SpeedDialAction 
                                icon={action.icon}
                                key={`session_list_action-${action.title}`}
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
                        )}
                    </SpeedDial>
                    }
                ></BottomNavigationAction>
                </BottomNavigation>
        </Box>
    );
}