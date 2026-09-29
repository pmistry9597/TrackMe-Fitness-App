"use client"
import { Box, Stack, Typography } from "@mui/material";
import FitnessCenterIcon from '@mui/icons-material/FitnessCenter';
import DirectionsRunIcon from '@mui/icons-material/DirectionsRun';
import '@fontsource/zen-dots';
import { keyframes } from "@emotion/react";
import LoginForm from "./login-form";
import { LoadedState } from "@/types/core_types";
import { invoke } from '@tauri-apps/api/core';

// Keyframe animation to move the orb back and forth
const slide = keyframes`
  0% { left: 0%; transform: translateX(0%); }
  100% { left: 100%; transform: translateX(-100%); }
`;

export type SplashProps = {
    loadedState: LoadedState|null,
};

export default function Splash({ loadedState } : SplashProps) {
    const primaryColor = '#00e5ff'; // Cyan glow color
    const isLoginState = loadedState === "Login";
    const isPassiveLoadingState = loadedState !== "Login";

    return <Stack 
        justifyContent="center" 
        alignItems="center"
        height="100dvh"
        width="100dvw"
        p={5}
    >
        <Box height="100px">
            <FitnessCenterIcon 
                sx={{
                    scale: 7.0,
                }}
                color="running"
            />
            <Box mt={-2}>
                <DirectionsRunIcon 
                    sx={{
                        scale: 5.0,
                    }}
                    color="lifting"
                />
            </Box>
        </Box>
      <Box sx={{ width: '100%', padding: '20px 0' }}>

    
    { isPassiveLoadingState ?
        <Box>
            {/* Horizontal Track Line */}
            <Box
            sx={{
                position: 'relative',
                width: '100%',
                height: 4,
                backgroundColor: 'rgba(0, 229, 255, 0.2)', // Faint track color
                borderRadius: 2,
            }}
            >
                {/* Moving Glowing Orb */}
                <Box
                sx={{
                    mt: -1,
                    position: 'absolute',
                    top: '50%',
                    width: 14,
                    height: 14,
                    borderRadius: '50%',
                    backgroundColor: primaryColor,
                    // Multiple shadow layers create the glowing neon effect
                    boxShadow: `0 0 8px ${primaryColor}, 0 0 16px ${primaryColor}, 0 0 24px ${primaryColor}`,
                    /* 
                    - Moves back and forth infinitely 
                    - ease-in-out creates natural deceleration at the edges
                    */
                    animation: `${slide} 2s ease-in-out infinite alternate`,
                }}
                />
            </Box>
        </Box> : <></> 
    }

    </Box>
        <Box>
            <Typography fontFamily="Zen Dots" fontStyle="italic" variant="h5">
                TRACKME FITNESS
            </Typography>
        </Box>

        { isLoginState ? 
            <Box
                mt={7}
                width="75%"
                >
                <LoginForm 
                    onSubmit={(username, password) => invoke<void>("try_login", {
                        username, 
                        password,
                    })}
                />
            </Box>
            : <></>
        }
    </Stack>
}