"use client"

import { useState } from 'react';
import { Calendar, dateFnsLocalizer, Views, type View, type Event, type EventPropGetter } from 'react-big-calendar';
import { format, parse, startOfWeek, getDay } from 'date-fns';
import { enUS } from 'date-fns/locale/en-US';

import 'react-big-calendar/lib/css/react-big-calendar.css';

const locales = { 'en-US': enUS };
const localizer = dateFnsLocalizer({
  format,
  parse,
  startOfWeek,
  getDay,
  locales,
});

export default function MyCalendar() {
  // 4. Critical: Control the state to keep buttons working in Next.js
  const [date, setDate] = useState(new Date());
  const [view, setView] = useState<View>(Views.MONTH);

  const onNavigate = (newDate: Date) => setDate(newDate);
  const onView = (newView: View) => setView(newView);

  const [events, setEvents]: [[Event], any] = useState([{
    title: "My big butt party",
    start: new Date("March 24, 2026"),
    end: new Date("March 26, 2026 15:20:00")
  }]);

  const eventPropGetter = (event: any, start: Date, end: Date, isSelected: boolean) => {
    const backgroundColor = isSelected ? "brown" : "#f5f";
    return {
        style: {
            backgroundColor,
        }
    }
  }

  const [selectedEvent, setSelectedEvent] = useState(null);

  const handleSelectEvent = (event: any) => {
    console.log(event)
    setSelectedEvent(event);
    // You can also open a modal or perform other actions here.
  };

  return (
    <div style={{ height: '80vh' }}>
      <Calendar
        localizer={localizer}

        events={events} // Add your events here
        eventPropGetter={eventPropGetter}

        selected={selectedEvent}
        onSelectEvent={handleSelectEvent}

        startAccessor="start"
        endAccessor="end"
        date={date}
        view={view}
        onNavigate={onNavigate}
        onView={onView}
      />
    </div>
  );
}