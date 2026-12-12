<!-- help-ids: Channel Haul, tool.set channel.haul, operandi.channel.haulAssign, operandi.channel.haulClear ; template: tool ; since: 0.1.0 -->
# Channel Haul

Channel Haul changes the selected channels when you drag in a 3D view, with the mouse button and direction you chose for each channel in the Channels panel.

## How to use

1. In the [Channels panel](../panels/channels.md), press a mouse button on a channel's **Haul** cell and drag sideways or up and down. That button and direction now belong to the channel, the channel is selected, and Channel Haul turns on.
2. To turn the tool on or off without assigning, press **C** over a 3D view. **Q** and **Esc** turn it off, like any tool. Starting another tool also turns it off, and Channel Haul replaces the tool that was open.
3. Drag in a 3D view with the assigned button and direction. The channels change as you drag.
4. Hold **Shift** to change them ten times faster, or **Control** ten times slower. Press the key after the mouse button goes down.
5. Release to finish. The whole drag is one undo step. **Esc** during a drag cancels it and puts the values back.

A channel you did not assign anything to uses the left button, sideways. A choice you made stays with the channel: it is saved with the scene, comes back when you select the item again, and a plain selection never overwrites it.

While the tool is on, clicks in a 3D view do not select. Turn it off to pick things again.

## Which channels change

A drag changes:

- the channels you selected in the Channels panel, and
- every channel with its own assignment on the items you selected.

Tool Properties lists them while the tool is on, each with its mouse mark, its name and its button and direction.

## Clearing assignments

Click a **Haul** cell for the menu:

| Entry | What it does |
|---|---|
| **Clear This Hauling Assignment** | Takes the choice away from the channels in that row. |
| **Clear All Hauling Assignments** | Takes the choices away from every channel of the items the panel shows. |

Each is one undo step. Deleting an item or a user channel removes its choices; a user channel you create later under the same name starts with none. Duplicating an item gives the copy the same choices.

## Properties

| Name | What it does | Default |
|---|---|---|
| Channel list | The channels a drag would change now, with each one's button and direction. Read-only: make choices in the Channels panel. | Empty until channels are selected |

## Tips

- Set the left button sideways on a few channels and the right button up and down on others, then one drag per button moves them all.
- A scene saved with hauling choices needs a build that knows them; an older build says the file was saved by a newer version instead of dropping them silently.

## Related

- [Channels panel](../panels/channels.md)
- [Channel panel](channel-panel.md)
- [Channel status lights](channel-status-lights.md)
