import { useEffect, useState } from 'react';
import { Box, FormControl, InputLabel, MenuItem, Select, SelectChangeEvent } from '@mui/material';

export type DurationPickerProps = {
    onChange: (newTotalMins: number) => void,
    totalMins: number,
};

export default function DurationPicker(props: DurationPickerProps) {
    const [hours, setHours] = useState<number>(0);
    const [minutes, setMinutes] = useState<number>(0);

    useEffect(() => {
        const newHours = Math.floor(props.totalMins / 60.0);
        const newMins = props.totalMins - (newHours * 60);
        setHours(newHours);
        setMinutes(newMins);
    }, [props.totalMins])

    // Generate options (0-23 hours, 0-59 minutes in increments of 5)
    const hourOptions: number[] = Array.from({ length: 24 }, (_, i) => i);
    const minuteOptions: number[] = Array.from({ length: 12 }, (_, i) => i * 5);

    const handleHoursChange = (event: SelectChangeEvent<number>) => {
        const newHours = Number(event.target.value);
        setHours(newHours);
        const totalMins = (newHours * 60) + minutes;
        props.onChange(totalMins);
    };

    const handleMinutesChange = (event: SelectChangeEvent<number>) => {
        const newMinutes = Number(event.target.value);
        setMinutes(newMinutes);
        const totalMins = (hours * 60) + newMinutes;
        props.onChange(totalMins);
    };

    return (
        <Box sx={{ display: 'flex', flexDirection: 'column', gap: 2, width: "100%" }}>      
            <Box sx={{ display: 'flex', gap: 2 }}>
            {/* Hours Dropdown */}
            <FormControl fullWidth size="small">
                <InputLabel id="hours-label">Hours</InputLabel>
                <Select
                labelId="hours-label"
                value={hours}
                label="Hours"
                onChange={handleHoursChange}
                >
                {hourOptions.map((h) => (
                    <MenuItem key={h} value={h}>
                    {/* {h} {h === 1 ? 'hr' : 'hrs'} */}
                    { h }
                    </MenuItem>
                ))}
                </Select>
            </FormControl>

            {/* Minutes Dropdown */}
            <FormControl fullWidth size="small">
                <InputLabel id="minutes-label">Minutes</InputLabel>
                <Select
                labelId="minutes-label"
                value={minutes}
                label="Minutes"
                onChange={handleMinutesChange}
                >
                {minuteOptions.map((m) => (
                    <MenuItem key={m} value={m}>
                    {m} min
                    </MenuItem>
                ))}
                </Select>
            </FormControl>
            </Box>
        </Box>
    );
}