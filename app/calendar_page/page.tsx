"use client"
import Image from "next/image";
import styles from "./page.module.css";

import MyCalendar from "./my-calendar";
import MyButton from "../my-button";
import { useMemo, useState } from "react";

export default function Home() {
  const [myButtonSelected, setMyButtonSelected] = useState(false);
  const myButtonOnSelect = () => {setMyButtonSelected(!myButtonSelected)} 

  const inner = useMemo(() => {
    return !myButtonSelected ? <><Image
          className={styles.logo}
          src="/next.svg"
          alt="Next.js logo"
          width={100}
          height={20}
          priority
        />
        <div className={styles.intro}>
          <h1>To get started, don't.</h1>
          <p className={styles.milf}>
            Looking for a starting point or more instructions? Head over to{" "}
            <a
              href="https://vercel.com/templates?framework=next.js&utm_source=create-next-app&utm_medium=appdir-template-tw&utm_campaign=create-next-app"
              target="_blank"
              rel="noopener noreferrer"
            >
              Templates
            </a>{" "}
            or the{" "}
            <a
              href="https://nextjs.org/learn?utm_source=create-next-app&utm_medium=appdir-template-tw&utm_campaign=create-next-app"
              target="_blank"
              rel="noopener noreferrer"
            >
              Learning
            </a>{" "}
            center.
          </p>
        </div>
        <div className={styles.ctas}>
          <a
            className={`${styles.primary} ${styles.milf}`}
            href="https://vercel.com/new?utm_source=create-next-app&utm_medium=appdir-template&utm_campaign=create-next-app"
            target="_blank"
            rel="noopener noreferrer"
          >
            <Image
              className={styles.logo}
              src="/vercel.svg"
              alt="Vercel logomark"
              width={16}
              height={16}
            />
            Deploy Now
          </a>
          <a
            className={styles.secondary}
            href="https://nextjs.org/docs?utm_source=create-next-app&utm_medium=appdir-template&utm_campaign=create-next-app"
            target="_blank"
            rel="noopener noreferrer"
          >
            Documentation
          </a>
        </div></> : ""}, [myButtonSelected])

  return (
    <div className={styles.page}>
      <main className={styles.main}>
        <MyButton selected={myButtonSelected} onSelect={myButtonOnSelect}></MyButton>
        {inner}
        <div className={styles.calendarWrap}>
          Here is some text
          <MyCalendar></MyCalendar>
        </div>
      </main>
    </div>
  );
}
