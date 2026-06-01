import { List, ListItem, ListItemButton, ListItemText, Typography } from "@mui/material";
import ChevronRightIcon from '@mui/icons-material/ChevronRight';
import { invoke } from '@tauri-apps/api/core';
import { SlidingMenu } from "./sliding_menu";

export type SelectWorkoutProps = {
    closeBackdropCallback: () => void,
    liftUpdatedCallback: () => void,
};

export function SelectWorkout(props: SelectWorkoutProps) {
    // const categories = ["Upper body", "Lower body"];
    // const otherList = ["Lance", "MJ", "Nguyen", "Sicily", "Boison"];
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

    function renderMenu(menuKey: string, goForward: (nextMenuKey: string) => void) {
        return  <List>
                    {itemsStore[menuKey].map((item: string) => <ListItem key={`select_workout_menu_${menuKey}_category_${item}`}>
                            <ListItemButton onClick={() => {
                                if (nextList[menuKey]) {
                                    goForward(nextList[menuKey]);
                                } else if (nextList[item]) {
                                    console.log("woops, not next!")
                                    goForward(nextList[item]);
                                }
                            }}>
                                <ListItemText primary={item} />
                                <ChevronRightIcon />
                            </ListItemButton>
                        </ListItem>)
                    }
                </List>
    }

    return <SlidingMenu 
                header={
                    <Typography variant="h5">
                        What's next for you?
                    </Typography>
                }
                renderMenuOnKey={renderMenu}
                defaultMenuKey="categories"
                closeCallback={props.closeBackdropCallback}
            />
}