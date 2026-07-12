import type { Metadata } from "next";
import { Geist, Geist_Mono, Qahiri } from "next/font/google";
import "./globals.css";
import { AppRouterCacheProvider } from "@mui/material-nextjs/v13-appRouter";
import BottomNav from "./nav/bottom-nav";
import ThemeWrap from "./ThemeWrap";

import '@fontsource/roboto/300.css';
import '@fontsource/roboto/400.css';
import '@fontsource/roboto/500.css';
import '@fontsource/roboto/700.css';

const geistSans = Geist({
  variable: "--font-geist-sans",
  subsets: ["latin"],
});

const geistMono = Geist_Mono({
  variable: "--font-geist-mono",
  subsets: ["latin"],
});

const yourmomsHouse = Qahiri({
  variable: "--yourmoms-house",
  weight: ["400"],
});

export const metadata: Metadata = {
  title: "Fitness Tracker Webapp",
  description: "Front end for Tauri Android App",
};

export default function RootLayout({
  children,
}: Readonly<{
  children: React.ReactNode;
}>) {
  return (
    <html lang="en" className={`${geistSans.variable} ${geistMono.variable} 
      ${yourmomsHouse.variable}`}>
      <body>
        <AppRouterCacheProvider>
          <ThemeWrap>
            {children}
          </ThemeWrap>
        </AppRouterCacheProvider>
        <ThemeWrap>
          <BottomNav />
        </ThemeWrap>
      </body>
    </html>
  );
}
