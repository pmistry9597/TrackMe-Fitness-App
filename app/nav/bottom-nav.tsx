"use client"
import BottomNavigation from '@mui/material/BottomNavigation';
import BottomNavigationAction from '@mui/material/BottomNavigationAction';
import SpeedIcon from '@mui/icons-material/Speed';
import TuneIcon from '@mui/icons-material/Tune';
import EventIcon from '@mui/icons-material/Event';
import AddIcon from '@mui/icons-material/Add';
import NavIcon from './nav-icon';
import { Box } from '@mui/material';
import { useRouter } from 'next/navigation';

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
                    onClick={() => router.push('/calendar_page')}
                />
                <BottomNavigationAction
                    label="Settings"
                    value="settings"
                    icon={<NavIcon label="Settings" icon={<TuneIcon sx={{scale: 1.0, mt: "-3px"}} />} />}
                />
                <BottomNavigationAction
                    label="Workout"
                    value="workout"
                    onClick={() => router.push('/workout')}
                    icon={<NavIcon label="Workout" icon={<AddIcon sx={{scale: 1.5, mt: "-3px"}} />} />}
                />
            </BottomNavigation>
        </Box>
    );
}