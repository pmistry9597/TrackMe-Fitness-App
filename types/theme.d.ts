import '@mui/material/styles';
import '@mui/material/CircularProgress'

// Custom colors for the theme for the 3 different workout types

declare module '@mui/material/styles' {
  interface Palette {
    running: Palette['primary'];
    lifting: Palette['primary'];
    bjj: Palette['primary'];
    appSecondary: Palette['primary'];
  }
  interface PaletteOptions {
    running?: PaletteOptions['primary'];
    lifting?: PaletteOptions['primary'];
    bjj?: PaletteOptions['primary'];
    appSecondary?: PaletteOptions['primary'];
  }
}

declare module '@mui/material/CircularProgress' {
    interface CircularProgressPropsColorOverrides {
        running: true;
        lifting: true;
        bjj: true;
    }
}

declare module '@mui/material/Chip' {
    interface ChipPropsColorOverrides {
        running: true;
        lifting: true;
        bjj: true;
    }
}

declare module '@mui/material/Button' {
    interface ButtonPropsColorOverrides {
        running: true;
        lifting: true;
        bjj: true;
    }
}

declare module '@mui/material/SvgIcon' {
    interface SvgIconPropsColorOverrides {
        running: true;
        lifting: true;
        bjj: true;
    }
}