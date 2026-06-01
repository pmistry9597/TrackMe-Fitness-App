"use client"
import { Box, Fab, Slide } from "@mui/material";
import React, { useState } from "react";
import ArrowBackIcon from '@mui/icons-material/ArrowBack';
import CloseIcon from '@mui/icons-material/Close';

export type SlidingMenuProps = {
    renderMenuOnKey: (menuKey: string, goForward: (nextMenuKey: string) => void) => React.JSX.Element,
    defaultMenuKey: string,
    header: React.ReactNode,
    closeCallback: () => void,
};

export function SlidingMenu(props: SlidingMenuProps) {
    // List of menu entries go to back on.
    const [hierarchyHistory, setHierarchyHistory] = useState<string[]>([props.defaultMenuKey]);
    function isCurrent(query: string) { return query === hierarchyHistory.at(-1) }
    const [forward, setForward] = useState(true);

    // Keep previous menu item (and associated component) alive until animation ends, meaning this list has max two items at a time.
    const [menusRendered, setMenusRendered] = useState<Set<string>>(new Set(hierarchyHistory));
    function addNewMenuRendered(menuKey: string) {
        setMenusRendered(prev => new Set([...prev, menuKey]));
    }
    function removeMenuRendered(menuKey: string) {
        setMenusRendered(prev => {
            const newMenusRendered = structuredClone(prev);
            // newMenusRendered.shift();
            newMenusRendered.delete(menuKey);
            return newMenusRendered;
        });
    }

    // Called by components to navigate menu.
    function goBackward() {
        hierarchyHistory.pop() as string; // We assume always a menu key there.
        addNewMenuRendered(hierarchyHistory.at(-1) as string); // We assume always a menu key there.
        setForward(false);
    }
    function goForward(newCurrent: string) {
        setHierarchyHistory(prev => prev.concat([newCurrent]));
        addNewMenuRendered(newCurrent);
        setForward(true);
    }

    // Direction for Slide component, changes whether we're going forward or backward
    function slideDirection(query: string) { return (isCurrent(query) === forward)? "left" : "right"; }

    function RenderMenu(mprops: {menuKey: string, key: string}) {
            return <Box position="absolute" width="100%" >
                <Slide direction={slideDirection(mprops.menuKey)} 
                    in={isCurrent(mprops.menuKey)}
                    onExited={() => removeMenuRendered(mprops.menuKey)}
                    mountOnEnter unmountOnExit>
                        <Box>
                            {props.renderMenuOnKey(mprops.menuKey, goForward)}
                        </Box>
                        {/* <Box /> */}
                </Slide>
            </Box>
        }

    return <Box sx={{width: "80%"}} display="flex" flexDirection="column">
        <Box sx={{pl: 3, pb: 1}}>
            {props.header}
        </Box>
        <Box position="relative" width="100%" minHeight="15em" sx={{overflowY: "auto"}}>
            {[...menusRendered].map(menuKey => <RenderMenu menuKey={menuKey} key={`sliding_menu_${menuKey}`} />)}
        </Box>
        <Box display="flex" flexDirection="row" justifyContent="space-between" mt={5}>
            <Fab onClick={goBackward} sx={{visibility: (hierarchyHistory.length > 1) ? "visible" : "hidden"}}>
                <ArrowBackIcon />
            </Fab>
            <Fab onClick={props.closeCallback}>
                <CloseIcon />
            </Fab>
        </Box>
    </Box>
}