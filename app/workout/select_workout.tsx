import { List, ListItem, ListItemButton, ListItemText, Typography } from "@mui/material";
import ChevronRightIcon from '@mui/icons-material/ChevronRight';
import { invoke } from '@tauri-apps/api/core';
import { SlidingMenu } from "./sliding_menu";
import { useEffect, useState } from "react";
import { LiftInfoInput, MenuItem } from "@/types/core_types";

export type SelectWorkoutProps = {
    closeBackdropCallback: () => void,
    liftUpdatedCallback: () => void,
};

export function SelectWorkout(props: SelectWorkoutProps) {
    function RenderMenu(mprops: {menuKey: string, goForward: (nextMenuKey: string) => void}) {    
        const [menuItems, setMenuItems] = useState<MenuItem[]>([]);
        useEffect(() => {
            async function load() {
                const menuItemsResponse = await invoke("pull_menu_from_key", {
                        menuKey: mprops.menuKey
                    })
                    .catch(err => console.log(`Error from core: ${err}`)
                ) as MenuItem[];
                console.log("menus:", menuItemsResponse)
                setMenuItems(menuItemsResponse);
            }
            load();
        }, [])

        return  <List>
                    {menuItems.map((item: MenuItem) => {
                        const isAction = !!item.action;
                        const name = isAction ? item.action.liftName : item.newMenu.menuKey;

                        return <ListItem key={`select_workout_menu_${mprops.menuKey}_category_${name}`}>
                            <ListItemButton onClick={() => {
                                if (isAction) {
                                    // TODO: when entry is actually an action (add lift)
                                    const infoInput: LiftInfoInput = {
                                        name,
                                        sets: { weighted: [] },
                                        active: true,
                                    };
                                    invoke("add_lift", { input: infoInput })
                                        .then(() => {
                                            props.liftUpdatedCallback();
                                            props.closeBackdropCallback();
                                        })
                                        .catch(err => console.log("Error from rust core:", err));
                                } else {
                                    const nextMenuKey = item.newMenu.menuKey;
                                    mprops.goForward(nextMenuKey);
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

    return <SlidingMenu 
                header={
                    <Typography variant="h5">
                        What's next for you?
                    </Typography>
                }
                renderMenuOnKey={(menuKey, goForward) => <RenderMenu menuKey={menuKey} goForward={goForward} />}
                defaultMenuKey="categories"
                closeCallback={props.closeBackdropCallback}
            />
}