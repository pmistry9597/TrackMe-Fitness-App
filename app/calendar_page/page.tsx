"use client"
import styles from "./page.module.css";

import MyCalendar from "./my-calendar";

export default function Home() {
  return (
    <div className={styles.page}>
      <main className={styles.main}>
        <div className={styles.calendarWrap}>
          Here is some text
          <MyCalendar></MyCalendar>
        </div>
      </main>
    </div>
  );
}
