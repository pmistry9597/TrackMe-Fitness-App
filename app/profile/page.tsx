"use client"
import { Avatar, Box, Button, Paper, Typography } from "@mui/material";
import { useEffect, useState } from "react";
import { invoke } from '@tauri-apps/api/core';
import { useRouter } from 'next/navigation';

export default function Profile() {
    const router = useRouter();

	const [username, setUsername] = useState("User");
    useEffect(() => {
		invoke<string>("get_username", {})
			.then((val) => setUsername(val))
			.catch(err => console.log(`Error from rust core: ${err}`))
	}, [])

    const signoutHandle = () => {
        invoke("signout", {})
			.then((val) => router.push("/"))
			.catch(err => console.log(`Error from rust core: ${err}`))
    };

    return (
        <main>
            <Box sx={{ bgcolor: "background.default", width: "100%", height: "100%", display: "flex", flexDirection: "column", alignItems: "center", justifyContent: "center" }}>

                <Box sx={{ padding: "20px", width: "100%", display: "flex", flexDirection: "column", alignItems: "center", justifyContent: "center" }}>
                    <Paper sx={{ width: "100%", padding: "20px", borderRadius: "100px" }}>
                        <Typography align="center" color="textPrimary" variant="h6">
                            My Profile
                        </Typography>
                    </Paper>
                </Box>

                <Box sx={{ padding: "20px", width: "100%", display: "flex", flexDirection: "column", alignItems: "center", gap: 2 }}>
                    <Avatar sx={{ width: 96, height: 96, fontSize: 40, bgcolor: "primary.main" }}>
                        {username.charAt(0).toUpperCase()}
                    </Avatar>

                    <Typography color="textPrimary" variant="h5">
                        {username}
                    </Typography>
                </Box>
				<Box
					width="100%"
					display="flex"
					flexDirection="column"	
					alignItems="center"
					pl={6}
					pr={6}
					pt={4}
				>
					<Button 
						onClick={signoutHandle}
						variant="contained" 
						color="error" 
						sx={{ 
							borderRadius: "20px",
							width: "100%",
						}}
					> Sign out </Button>
				</Box>

            </Box>
        </main>
    );
}