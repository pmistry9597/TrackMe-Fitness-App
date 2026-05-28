import { Box } from '@mui/material';
import { ReactNode } from 'react';

export interface NavIconProps {
    label: string,
    icon: ReactNode,
}

export default function NavIcon(props: NavIconProps) {
    return <div style={{display: "flex", flexDirection: "column", alignItems: "center"}}>
        {props.icon}
        <Box sx={{pt: "10px"}}>{props.label}</Box>
    </div>
}