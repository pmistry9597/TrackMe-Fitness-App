import { useState, type FormEvent } from "react";
import {
	Box,
	Button,
	CircularProgress,
	TextField,
	Typography,
	IconButton, 
	InputAdornment
} from "@mui/material";
import DirectionsRunIcon from '@mui/icons-material/DirectionsRun';
import Visibility from "@mui/icons-material/Visibility";
import VisibilityOff from "@mui/icons-material/VisibilityOff";

export interface LoginFormProps {
	/** Reject/throw to show an error; resolve on success. */
	onSubmit: (username: string, password: string) => Promise<void>;
}

export default function LoginForm({ onSubmit }: LoginFormProps) {
	const [username, setUsername] = useState("");
	const [password, setPassword] = useState("");
	const [showPassword, setShowPassword] = useState(false);
	const [error, setError] = useState<string | null>(null);
	const [submitting, setSubmitting] = useState(false);

	const canSubmit = username.trim() !== "" && password !== "" && !submitting;

	async function handleSubmit(e: FormEvent) {
		e.preventDefault();
		if (!canSubmit) return;

		setError(null);
		setSubmitting(true);
		try {
			await onSubmit(username.trim(), password);
		} catch (err) {
			console.log(`Error from rust core: ${err}`)
			// Tauri invoke() rejects with a plain string
			setError(err instanceof Error ? err.message : String(err));
		} finally {
			setPassword("");
			setSubmitting(false);
		}
	}

	return (
		<Box
            component="form"
            onSubmit={handleSubmit}
            noValidate
            sx={{
                display: "flex",
                flexDirection: "column",
                alignItems: "center",
                gap: 1.75,
                "& input:-webkit-autofill": {
                WebkitTextFillColor: "inherit",
                transition: "background-color 600000s 0s",
                },
            }}
        >
			<TextField
				label="Username"
				value={username}
				onChange={(e) => setUsername(e.target.value)}
				autoComplete="username"
				autoFocus
				fullWidth
				size="small"
				disabled={submitting}
				slotProps={{htmlInput: {sx: (theme) => ({ ...theme.typography.body1, })}}} 
			/>

			<TextField
				label="Password"
				type={showPassword ? "text" : "password"}
				value={password}
				onChange={(e) => setPassword(e.target.value)}
				autoComplete="current-password"
				fullWidth
				size="small"
				disabled={submitting}
				slotProps={{
					htmlInput: {
						sx: (theme) => ({ ...theme.typography.body1 }),
						autoCapitalize: "off",
						autoCorrect: "off",
						spellCheck: false,
					},
					input: {
						endAdornment: (
							<InputAdornment position="end">
								<IconButton
									aria-label={showPassword ? "Hide password" : "Show password"}
									onClick={() => setShowPassword((v) => !v)}
									onMouseDown={(e) => e.preventDefault()}
									edge="end"
									size="small"
									disabled={submitting}
								>
									{showPassword ? <VisibilityOff fontSize="small" /> : <Visibility fontSize="small" />}
								</IconButton>
							</InputAdornment>
						),
					},
				}}
			/>

			{/* Reserves its line so the layout doesn't jump when an error appears */}
			<Typography
                variant="body2"
                color="error"
                role="alert"
                sx={{ minHeight: "1.25em", lineHeight: 1.25, mt: -0.5 }}
                >
                {error}
                </Typography>

            <Button
                type="submit"
                variant="outlined"
                disabled={!canSubmit}
                disableRipple
                sx={{
                    mt: 0.5,
                    minHeight: 40,
                    minWidth: 200,
                    borderRadius: 5,
                    p: 1,
                    textTransform: "none",
                    fontWeight: 400,
                    letterSpacing: "0.06em",
                    color: "text.primary",
                    // borderColor: "white",
                    // border: "3px solid #555",
                    transition: "border-color 0.2s ease",
                    "&:hover": { borderColor: "text.primary", backgroundColor: "transparent" },
                }}
                >
				{submitting ? <CircularProgress size={22} color="inherit" /> 
                :
                    <>
                        <DirectionsRunIcon />
                        <Typography
                            variant="body2"
                        >
                            LETS GO!
                        </Typography>
                    </>
                }
			</Button>
		</Box>
	);
}