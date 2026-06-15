"use client"
import { Calendar, dateFnsLocalizer, Views, ToolbarProps, View } from 'react-big-calendar';
import { format } from 'date-fns/format';
import { parse } from 'date-fns/parse';
import { startOfWeek } from 'date-fns/startOfWeek';
import { getDay } from 'date-fns/getDay';
import { enUS } from 'date-fns/locale/en-US';

// MUI Core Components
import { 
  Card, 
  Button, 
  ButtonGroup, 
  Typography, 
  IconButton, 
  Box, 
  useTheme, 
  alpha, 
  Paper,
  Stack
} from '@mui/material';

// MUI Icons
import ChevronLeftIcon from '@mui/icons-material/ChevronLeft';
import ChevronRightIcon from '@mui/icons-material/ChevronRight';
import TodayIcon from '@mui/icons-material/Today';

// Import base structural styles (Theming overrides are injected below)
import 'react-big-calendar/lib/css/react-big-calendar.css';
import { useEffect, useState } from 'react';

// 1. Configure localizer using date-fns
const locales = { 'en-US': enUS };
const localizer = dateFnsLocalizer({
  format,
  parse,
  startOfWeek,
  getDay,
  locales,
});

// 2. Custom Material UI Toolbar
const MaterialToolbar = (setLabel: (newLabel: string) => void, 
                        setView: (newView: View) => void, 
                        barProps: ToolbarProps<any, any>
  ) => {
  const { label, onNavigate, onView, view } = barProps;
  // const { label, onNavigate, view } = barProps;
  useEffect(() => {
    setLabel(label)
  }, [label]);

  return (
    <Box 
      display="flex" 
      justifyContent="space-between" 
      alignItems="center" 
      p={2} 
      borderBottom="1px solid"
      borderColor="divider"
    >
      {/* Navigation Buttons */}
      <Box display="flex" alignItems="center" gap={1}>
        <Button 
          variant="outlined" 
          size="small" 
          startIcon={<TodayIcon />}
          onClick={() => onNavigate('TODAY')}
        >
          Today
        </Button>
        <IconButton size="small" onClick={() => onNavigate('PREV')}>
          <ChevronLeftIcon />
        </IconButton>
        <IconButton size="small" onClick={() => onNavigate('NEXT')}>
          <ChevronRightIcon />
        </IconButton>
      </Box>

      {/* Date Title */}
      {/* <Typography variant="h6" fontWeight="500" component="h2">
        {label}
      </Typography> */}

      {/* View Selectors */}
      <ButtonGroup variant="contained" size="small" disableElevation>
        <Button 
          variant={view === Views.MONTH ? 'contained' : 'outlined'}
          // onClick={() => onView(Views.MONTH)}
          onClick={() => setView(Views.MONTH)}
          sx={{
            borderTopLeftRadius: "10px",
            borderBottomLeftRadius: "10px",
          }}
        >
          Month
        </Button>
        <Button 
          variant={view === Views.WEEK ? 'contained' : 'outlined'}
          // onClick={() => onView(Views.WEEK)}
          onClick={() => setView(Views.WEEK)}
        >
          Week
        </Button>
        <Button 
          variant={view === Views.DAY ? 'contained' : 'outlined'}
          // onClick={() => onView(Views.DAY)}
          onClick={() => setView(Views.DAY)}
          sx={{
            borderTopLeftRadius: "10px",
            borderBottomLeftRadius: "10px",
          }}
        >
          Day
        </Button>
      </ButtonGroup>
    </Box>
  );
};

// 3. Main Calendar Component
interface MuiCalendarProps {
  events: Array<{
    title: string;
    start: Date;
    end: Date;
    allDay?: boolean;
  }>;
}

export default function MaterialCalendar({ events }: MuiCalendarProps) {
  const theme = useTheme();

  // Custom Event Element styling adhering to Material Design surfaces
  const eventStyleGetter = (event: any) => {
    return {
      style: {
        backgroundColor: theme.palette.primary.main,
        borderRadius: '4px',
        opacity: 0.9,
        color: theme.palette.primary.contrastText,
        border: 'none',
        display: 'block',
        fontSize: theme.typography.caption.fontSize,
        fontWeight: 500,
        padding: '2px 6px',
        boxShadow: theme.shadows[1],
      }
    };
  };

  const [currentDate, setCurrentDate] = useState(new Date());
  const [view, setView] = useState<View>(Views.WEEK);
  const [label, setLabel] = useState("");

  // CSS Overrides to apply Material Design theme system to structural classes
  const calendarStyles = {
    height: '75vh',
    fontFamily: theme.typography.fontFamily,
    width: "95vw",
    '& .rbc-header': {
      padding: '12px 4px',
      fontWeight: 600,
      color: theme.palette.text.secondary,
      fontSize: theme.typography.body2.fontSize,
      borderBottom: `2px solid ${theme.palette.divider}`,
    },
    '& .rbc-month-view': {
      borderRadius: '0 0 4px 4px',
      borderColor: theme.palette.divider,
    },
    '& .rbc-day-bg': {
      '&:hover': {
        backgroundColor: alpha(theme.palette.action.hover, 0.04),
      }
    },
    '& .rbc-today': {
      backgroundColor: alpha(theme.palette.primary.main, 0.04),
    },
    '& .rbc-off-range-bg': {
      backgroundColor: theme.palette.action.disabledBackground,
      opacity: 0.4,
    },
    '& .rbc-month-row': {
      borderColor: theme.palette.divider,
    },
    '& .rbc-day-bg + .rbc-day-bg': {
      borderLeft: `1px solid ${theme.palette.divider}`,
    },
  };

  return <Box>
    {/* <Card elevation={2} sx={{ borderRadius: 2, overflow: 'hidden' }}> */}
      <Paper sx={{width: "100%", padding: "20px", borderRadius: "100px"}}>
          <Stack direction="row" justifyContent="center" alignItems="center">
              <Box sx={{pl: 2}}>
              <Typography align="center" color="textPrimary" variant="h6">
                  {/* Current Lifting */}
                  { label }
              </Typography>
              </Box>
          </Stack>
      </Paper>
      <Box sx={calendarStyles}>
        <Calendar
          localizer={localizer}
          events={events}
          startAccessor="start"
          endAccessor="end"
          // defaultView={Views.WEEK}
          view={view}
          views={[Views.MONTH, Views.WEEK, Views.DAY]}
          eventPropGetter={eventStyleGetter}

          // formats={{
          //   timeGutterFormat: () => ''
          // }}
          step={120}
          timeslots={1}
          // min={minTime} // Start grid at 8 AM
          // max={maxTime} // End grid at 6 PM
          defaultDate={new Date(2026, 5)}
          onNavigate={setCurrentDate}
          date={currentDate}

          components={{
            toolbar: (barProps) => MaterialToolbar(setLabel, setView, barProps), // Injects customized MUI toolbar header
          }}
        />
      </Box>
      {/* </Card> */}
    </Box>
}
