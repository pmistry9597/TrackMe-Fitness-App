import { Box, Alert } from '@mui/material';

export type FloatingBannerProps = {
    message: string,
    open: boolean,
    setOpen: (newOpen: boolean) => void,
};

export default function FloatingBanner(props: FloatingBannerProps) {
  if (!props.open) return null;

  return (
    <Box sx={{ position: 'fixed', top: 0, left: 0, right: 0, zIndex: 1500 }}>
      <Alert severity="info" onClose={() => props.setOpen(false)}>
        { props.message }
      </Alert>
    </Box>
  );
}