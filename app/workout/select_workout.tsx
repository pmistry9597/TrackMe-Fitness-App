import { List, ListItem, ListItemButton, ListItemText, Typography } from "@mui/material";
import ChevronRightIcon from '@mui/icons-material/ChevronRight';
import { invoke } from '@tauri-apps/api/core';
import { SlidingMenu } from "./sliding_menu";
import { useEffect, useState } from "react";
import { LiftUIInfoInput, MenuItem, NIL_UUID } from "@/types/core_types";
import { UUID } from "crypto";

export type SelectWorkoutProps = {
    sessionId: UUID,
    closeBackdropCallback: () => void,
    liftUpdatedCallback: () => void,
};

export function SelectWorkout(props: SelectWorkoutProps) {
    return <SlidingMenu 
                header={
                    <Typography variant="h5">
                        What's next for you?
                    </Typography>
                }
                renderMenuOnKey={(menuKey, goForward) => <RenderMenu 
                    parentProps={props} 
                    menuKey={menuKey} 
                    goForward={goForward}
                />}
                defaultMenuKey={NIL_UUID}
                closeCallback={props.closeBackdropCallback}
            />
}

function RenderMenu(props: {menuKey: any, goForward: (nextMenuKey: any) => void, parentProps: SelectWorkoutProps}) {    
    const [menuItems, setMenuItems] = useState<MenuItem[]>([]);
    useEffect(() => {
        async function load() {
            const menuItemsResponse = await invoke("pull_menu_from_key", {
                    menuKey: props.menuKey
                })
                .catch(err => console.log(`Error from core: ${err}`)
            ) as MenuItem[];
            // console.log("menus:", menuItemsResponse)
            setMenuItems(menuItemsResponse);
        }
        load();
    }, [])

    return  <List>
                {menuItems.map((item: MenuItem) => {
                    const isAction = !!item.action;
                    const name = isAction ? item.action.liftName : item.newMenu.name;

                    return <ListItem key={`select_workout_menu_${props.menuKey}_category_${name}`}>
                        <ListItemButton onClick={() => {
                            if (isAction) {
                                // console.log("Action struct:", item)
                                const infoInput: LiftUIInfoInput = {
                                    // name,
                                    // sets: { weighted: [] },
                                    // active: true,
                                    liftTypeId: item.action.liftTypeId,
                                };
                                invoke("add_lift", { 
                                        input: infoInput,
                                        sessionId: props.parentProps.sessionId,
                                    })
                                    .then(() => {
                                        props.parentProps.liftUpdatedCallback();
                                        props.parentProps.closeBackdropCallback();
                                    })
                                    .catch(err => console.log("Error from rust core:", err));
                            } else {
                                const nextMenuKey = item.newMenu.menuKey;
                                props.goForward(nextMenuKey);
                            }
                        }}>
                            <ListItemText primary={name} />
                            {isAction ? <></> : <ChevronRightIcon />}
                        </ListItemButton>
                    </ListItem>
                    })
                }
            </List>
}