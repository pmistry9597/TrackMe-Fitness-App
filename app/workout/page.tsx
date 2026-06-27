"use client"
import { useEffect, useState } from "react";
import LiftSessionComponent from "./lift-session-component";
import { invoke } from '@tauri-apps/api/core';
import { UUID } from "crypto";
import { useRouter } from "next/navigation";

export default function Home() {
    const [sessionId, setSessionId] = useState<UUID|null>(null);
    const router = useRouter();

    useEffect(() => {
        async function load() {
            const _sessionId: UUID = await invoke('get_active_session')
                .catch((err) => console.log(`Error from rust core: ${err}`)) as UUID;
            setSessionId(_sessionId);
        }
        load();
    }, [])

    return <LiftSessionComponent 
        closeButtonInfo={{
            text: "Close Workout",
            onClick: () => () => invoke("set_active_session", {})
                        .then(_val => router.push("/"))
                        .catch(err => console.log(`Error from rust core: ${err}`))
        }}
        sessionId={sessionId}
    />
}