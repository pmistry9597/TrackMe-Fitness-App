import { List, ListItem, ListItemButton, ListItemText, Typography } from "@mui/material";
import ChevronRightIcon from '@mui/icons-material/ChevronRight';
import { invoke } from '@tauri-apps/api/core';
import { SlidingMenu } from "./sliding_menu";
import { useEffect, useState } from "react";
import { MenuItem } from "@/types/core_types";

export type SelectWorkoutProps = {
    closeBackdropCallback: () => void,
    liftUpdatedCallback: () => void,
};

export function SelectWorkout(props: SelectWorkoutProps) {
    // const categories = ["Upper body", "Lower body"];

    return <SlidingMenu 
                header={
                    <Typography variant="h5">
                        What's next for you?
                    </Typography>
                }
                renderMenuOnKey={(menuKey, goForward) => <RenderMenu menuKey={menuKey} goForward={goForward} />}
                // renderMenuOnKey={(menuKey, goForward) => RenderMenu({menuKey, goForward})}
                defaultMenuKey="categories"
                closeCallback={props.closeBackdropCallback}
            />
}

function RenderMenu(props: {menuKey: string, goForward: (nextMenuKey: string) => void}) {
    const otherList = ["Lance", "MJ", "Nguyen", "Sicily", "Boison"];
    const itemsStore: Record<string, any> = {
        "categories" : ["Upper body", "Lower body"],
        "otherList" : ["Papi", "Gloria"],
        "Pants carlas" : ["Giraffe", "Michael"],

        "Lance Armsrong" : ["Jun ho", "David Wrong", "yisheen"],
        "Can'ts armlong" : ["help", "me"],
    };

    const nextList: Record<string, any> = {
        "categories" : "otherList",
        "otherList" : "Pants carlas",

        "Giraffe" : "Lance Armsrong",
        "Michael" : "Can'ts armlong",
    };
    
    const [menuItems, setMenuItems] = useState<MenuItem[]>([]);
    useEffect(() => {
        async function load() {
            const menuItemsResponse = await invoke("pull_menu_from_key", {
                    menuKey: props.menuKey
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

                    return <ListItem key={`select_workout_menu_${props.menuKey}_category_${name}`}>
                        <ListItemButton onClick={() => {
                            // if (nextList[props.menuKey]) {
                            //     props.goForward(nextList[props.menuKey]);
                            // } else if (nextList[name]) {
                            //     console.log("woops, not next!")
                            //     props.goForward(nextList[name]);
                            // }
                            if (isAction) {
                                // TODO: when entry is actually an action (add lift)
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