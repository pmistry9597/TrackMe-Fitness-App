"use client"
import { CSSProperties, useMemo, useState } from 'react';

export interface MyButtonProps {
    selected: boolean,
    onSelect: () => void,
}

export default function MyButton(props: MyButtonProps) {
    // const [clicked, setClick] = useState(false);
    // const clickClosure = () => {setClick(!clicked)};

    const fontSettings = {
        fontFamily: "var(--font-geist-sans)",
        fontWeight: 500,
    };
    // const backgroundColor = clicked ? "red" : "#fff";
    const dynamicCSS: CSSProperties = useMemo(() => {
        const css: CSSProperties = {
            backgroundColor: "#fff",
            color: "#000",
        }
        // const addedProps: CSSProperties = {}
        if (props.selected) {
            // css.backgroundColor = "grey"
            // css.color = "#fff"
            css.boxShadow = "0 0 10px 5px #0ff"
        }
        return css
    }, [props.selected]);
    const styling: CSSProperties = {
        ...fontSettings,
        borderRadius: "8px",
        padding: "10px",
        marginBottom: "20px",
        ...dynamicCSS,
        // backgroundColor,
        // color: "#000",
    };

    return <div style={styling} onClick={props.onSelect}>
            Button stuff
        </div>
}