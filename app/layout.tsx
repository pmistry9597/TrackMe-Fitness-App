"use client"
import { Geist, Geist_Mono, Qahiri } from "next/font/google";
import "./globals.css";
import { AppRouterCacheProvider } from "@mui/material-nextjs/v13-appRouter";
import BottomNav from "./nav/bottom-nav";
import ThemeWrap from "./ThemeWrap";

import '@fontsource/roboto/300.css';
import '@fontsource/roboto/400.css';
import '@fontsource/roboto/500.css';
import '@fontsource/roboto/700.css';
import Splash from "./splash";
import { useEffect, useState } from "react";

import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import FloatingBanner from "./alert_banner";
import { LoadedState } from "@/types/core_types";

const geistSans = Geist({
    variable: "--font-geist-sans",
    subsets: ["latin"],
});

const geistMono = Geist_Mono({
    variable: "--font-geist-mono",
    subsets: ["latin"],
});

export default function RootLayout({
    children,
}: Readonly<{
    children: React.ReactNode;
}>) {

    const [loadedState, setLoadedState] = useState<LoadedState|null>(null);
    useEffect(() => {
        invoke<LoadedState>("is_app_loaded", {})
            .then((val) => setLoadedState(val))
            .catch(err => console.log(`Error from rust core: ${err}`))
    }, [])
    useEffect(() => {
    const unlisten = listen<LoadedState>("loaded_updated", event => {
        setLoadedState(event.payload);
    });

    return () => {
        unlisten.then(f => f());
    };
  }, [])

  const [open, setOpen] = useState(false);
  const [message, setMessage] = useState("There's nothing to see here!");
  useEffect(() => {
    const unlisten = listen<any>("status_update", event => {
        console.log("Status:", JSON.stringify(event.payload))
        setMessage(JSON.stringify(event.payload));
        setOpen(true);
    });

    return () => {
        unlisten.then(f => f());
    };
  }, [])

  return (
    <html lang="en" className={`${geistSans.variable} ${geistMono.variable}`}>
      <body>
        <FloatingBanner 
          open={open}
          setOpen={setOpen}
          message={message}
        />
        <AppRouterCacheProvider>
            {loadedState === "Ready" ? 
                <ThemeWrap> { children } </ThemeWrap> : 
                <ThemeWrap> <Splash loadedState={loadedState} /> </ThemeWrap>
            }
        </AppRouterCacheProvider>
        {loadedState === "Ready" ? 
            <ThemeWrap>
            <BottomNav />
            </ThemeWrap> : <></>
        }
      </body>
    </html>
  );
}
