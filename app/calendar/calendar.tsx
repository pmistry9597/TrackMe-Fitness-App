"use client"
import { Calendar, dateFnsLocalizer, Views, ToolbarProps, View, DateCellWrapperProps, EventPropGetter } from 'react-big-calendar';
import { format } from 'date-fns/format';
import { parse } from 'date-fns/parse';
import { startOfWeek } from 'date-fns/startOfWeek';
import { getDay } from 'date-fns/getDay';
import { enUS } from 'date-fns/locale/en-US';
import { isSameDay } from 'date-fns';

// MUI Core Components
import {  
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
import React, { Children, useEffect, useMemo, useState } from 'react';
import { Dayjs } from 'dayjs';
import { UUID } from 'crypto';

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
export type Event = {
  title: string;
  start: Date;
  end: Date;
  allDay?: boolean;
  sessionId: UUID,

  sessionEventType: SessionEventInfo;
};
export type SessionEventInfo = {
  lift?: {
    // sessionId: UUID,
    liftCount: number,
    setCount: number,
    categoryNames: string[],
  },
  run?: {  },
};

type MuiCalendarProps = {
  events: Event[],
  setSelectedEvent: (event: Event) => void,
};

export default function MaterialCalendar({ events, setSelectedEvent }: MuiCalendarProps) {
  const theme = useTheme();

  const titleToColorMap: Record<string, string> = useMemo(() => {
    return {
    "Run" : theme.palette.running.main,
    "Lift" : theme.palette.lifting.main,
    "BJJ" : theme.palette.bjj.main,
    }
  }, []);

  // Custom Event Element styling adhering to Material Design surfaces
  const eventStyleGetter = (event: Event, _start: Date, _end: Date, _isSelected: boolean) => {
    const bgcolor = titleToColorMap[event.title];

    return {
      style: {
        backgroundColor: bgcolor,
        borderRadius: '4px',
        opacity: 0.9,
        color: theme.palette.primary.contrastText,
        border: 'none',
        fontSize: theme.typography.body1.fontSize,
        // fontWeight: 500,
        // padding: '2px 6px',
        boxShadow: theme.shadows[1],

        display: 'flex',
        justifyContent: "center",
        alignItems: "center",
        textAlign: "center",
      }
    };
  };

  const [currentDate, setCurrentDate] = useState(new Date());
  const [view, setView] = useState<View>(Views.MONTH);
  const [label, setLabel] = useState("");

  // CSS Overrides to apply Material Design theme system to structural classes
  const calendarStyles = {
    height: '75vh',
    fontFamily: theme.typography.fontFamily,
    width: "95vw",
    '& .rbc-header': {
      padding: '12px 4px',
      paddingBottom: '20px',
      fontWeight: 600,
      color: theme.palette.text.secondary,
      fontSize: theme.typography.body2.fontSize,
      borderBottom: `2px solid #ddd`,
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
      borderLeft: `1px solid #ddd`,
    },

    // Adjustments for week view: remove time column and horizontal gridlines
    '& .rbc-time-gutter, .rbc-time-view .rbc-time-gutter': {
      width: "0px !important",
      minWidth: "0px !important",
      display: "none !important",
    },
    '& .rbc-time-view': {
      border: "none !important",
    },
    '& .rbc-timeslot-group': {
      borderBottom: "none !important",
    },
    '& .rbc-day-slot .rbc-time-slot': {
      borderTop: "none !important",
    },
    // Header left gutter removal
    '& .rbc-time-header-gutter, .rbc-time-header .rbc-time-header-gutter': {
      width: "0px !important",
      minWidth: "0px !important",
      display: "none !important",
      border: "none !important",
    },

    // Rounded events container border.
    '& .rbc-time-view .rbc-time-content': {
      // marginTop: "15px",
      borderLeft: "none !imporant",
      border: `1px solid #ddd`, /* Adds a full border around the event area */
      borderRadius: "8px",    /* Rounds the corners */
      overflow: "hidden",      /* Prevents event elements from clipping the rounded corners */
    },
    '& .rbc-time-view .rbc-time-header': {
      border: "1px solid #ddd",
      borderRadius: "8px",
    },
    '& .rbc-time-view .rbc-time-gutter .rbc-timeslot-group, .rbc-time-view .rbc-time-header-gutter': {
      borderRight: "none !important", /* Removes the extra line bleeding into your box */
    }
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
          onSelectEvent={(event) => {
            setSelectedEvent(event);
          }}
          events={events}
          startAccessor="start"
          endAccessor="end"
          // defaultView={Views.WEEK}
          view={view}
          views={[Views.MONTH, Views.WEEK, Views.DAY]}
          eventPropGetter={eventStyleGetter as EventPropGetter<Event>}
          formats={{
            eventTimeRangeFormat: () => '',
            timeGutterFormat: () => '',
          }}
          step={120}
          timeslots={1}
          // min={minTime} // Start grid at 8 AM
          // max={maxTime} // End grid at 6 PM
          defaultDate={new Date(2026, 5, 1)}
          onNavigate={setCurrentDate}
          date={currentDate}

          components={{
            toolbar: (barProps) => MaterialToolbar(setLabel, setView, barProps), // Injects customized MUI toolbar header
            dateCellWrapper: props => <CustomDateCellWrapper view={view} dateCellProps={props} events={events} />,
          }}
        />
      </Box>
      {/* </Card> */}
    </Box>
}

const CustomDateCellWrapper = (props: { events: Event[], dateCellProps: DateCellWrapperProps, view: View }) => {
  const { children, value } = props.dateCellProps;
  const events = props.events;

  // Check if there are any events on this specific day
  const hasEvents = events.some((event: any) =>
    // event.startisSame === value, 'day'
    isSameDay(event.start, value),
  );
  const isDayView = props.view === "day";

  return (
    React.cloneElement(Children.only(children), {
      style: {
        ...children.props.style, // Retain the calendar's built-in flex positioning styles
        // border: '2px solid red', // Add your custom border safely here
      },
      children: (!hasEvents && isDayView) ? <Box display="flex" justifyContent="center" alignItems="center" height="100%">
        <Typography variant='caption'>No sessions to show</Typography>
      </Box> : <></>
    })
  );
};