# Automations

Automations runs a short list of steps for you when something happens: at a time you choose, when another app on this device says so, when another program calls a web address, or when you press a button.

## What it's for

Use it for the small jobs you would otherwise do by hand or forget: back up a folder every night, check that your website still answers, warn you when a disk is almost full, post to a team chat when a form is sent. It works like n8n or Zapier, but it runs on your own device. A step can also run on another of your machines, for example a Raspberry Pi in the garage. Every run is recorded step by step, so you can see what happened and why.

## Before you start

- Automations isn't released yet. It runs programs and keeps passwords and tokens, so until the Newbound security changes it depends on are released, install it only on a test device. The [README](../README.md) explains how to make one, and [security.md](security.md) says what it can do.
- Only admins can use it. Anyone else who opens it is sent to the sign-in page.
- To run steps on your other machines, you need the **Peers** app. A machine (a peer) is another device your Newbound is connected to. That machine needs Automations too, and it has to give this device the `admin` group (**Security** → Connected devices).
- To be told when a run fails, you need a Newbound that has **Alerts** (the bell at the right of the header).

## How to use it

### Make an automation from a sentence

1. Open **Automations** and press **New automation**. With no automations yet, this page is the first thing you see.
2. The page asks **What should happen?** and shows a sentence: "When *choose a moment*, then *choose what to do*".
3. Click *choose a moment*, then click one of **At a time I choose**, **When I press a button**, **When something happens in Newbound** or **When another program calls a web address**.
4. Click *choose what to do*, then click a step, for example **Check a website** or **Post to a chat**.
5. The new automation opens in the simple view. Fill in the step, then press **Save**.

### Start from a recipe

Under **Or start from a recipe** there are six ready-made automations:

| Recipe | What it makes |
|---|---|
| **Back up a folder every night** | Zips a folder into another folder; if it fails, posts to a chat or just marks the run failed |
| **Warn me when a disk is almost full** | Checks the disks of the machines you choose and posts to a chat when one is over the limit |
| **Tell me if my website goes down** | Opens your site every few minutes and posts to a chat if it's down |
| **Post to a chat when a form is sent** | Gives you a web address for your form; what the form sends goes to your chat |
| **Tell me when a machine goes offline** | Checks one of your machines and posts to a chat when it's offline |
| **Do the same thing on all my machines** | Runs one script on each machine you choose when you press **Run** |

1. Click a recipe. It opens as a sentence with blanks, such as "Every *how often*, open *which address*; if it's down, post to *which chat*."
2. Click each blank and fill it in. The line under the sentence counts the blanks that are left.
3. When it says **Ready to save**, press **Save**.

For a chat, paste the chat's "incoming webhook" address (Slack, Discord and Teams all have one), or choose a saved credential that holds it. For a folder, the folder browser starts at **Places** (your home folder, the drives or the root folder, and mounted disks); click a folder to open it, then press **Use this folder**.

If you choose "post to a chat if it fails" in the backup recipe, saving it also saves a second automation that posts the failure, and sets it to start when the backup fails.

### Run up to a step

Each step in the simple view has **Run up to here**.

1. Press **Run up to here**. If any of those steps change something or reach someone, a heads-up lists them first; press **Run** there. Automations saves first, then runs the steps up to and including this one, for real. Later steps don't run. For a webhook or event trigger it starts with the last real message; **Change…** in the heads-up lets you give another example.
2. The result appears in the step: **It worked**, **It failed** or **It didn't run**, with what the step gave back.
3. Press **Use** next to a value to copy a reference to it for a later step. **Raw** shows the step's whole answer as JSON. **Open the run** shows the full run.

The run's label says **run up to 2** (the step's place). It never raises an alert and never starts the automation that runs on failure, because you're watching it.

### Use the full editor

**Open the full editor** (on the start screen and under the steps) shows every option. **Simple view** returns to the simple view. Each automation remembers its view in this browser.

The full editor has three parts:

- **When**: the trigger. Choose **Manual**, **Schedule**, **Event** or **Webhook** (see below).
- **Then**: the steps, in order. **Add step** offers the same goals as the start screen, grouped as **Tell someone**, **Files**, **My machines**, **The web** and **Decide**, plus **Build your own:** **Command**, **Script**, **HTTP request** and **MCP tool**. A step that can't be used here is gray and says why.
- **Automation options**: what to do if a run starts while the last one is still going (**Skip this run** or **Queue it (at most 10)**), **Run timeout, seconds**, and **On failure, start** (another automation to run when this one fails).

A list of names and values (variables, headers, parameters, form fields, **Only when**) takes each name once. If you rename one to a name that's already there, Automations says so and keeps the old name.

Each step has its own **Options**: **Machine** (where it runs), **Retries** (up to 5), **Timeout, seconds**, **Only if** (skip the step unless something is true) and **May fail without stopping the run**. Its ⋯ menu has **Move up**, **Move down**, **Duplicate** and **Delete step**.

### Use a value from an earlier step

Fields that accept values from elsewhere have a **{ }** button (or press Ctrl+Space in the field). It lists the trigger's data, what each earlier step gave back (with the values from the last run), this run's id, the automation's name and your credentials. Press Enter or click to insert one. It is inserted as a reference such as `{{steps.s1.output.down}}`. When a field holds only one reference, it shows as a chip such as "Open my website › Is down"; ✕ clears it.

### Choose when it runs

- **Schedule**: every *n* minutes, hours, days or weeks. Days and weeks also take a time of day (HH:MM). **Use cron** takes a five-field cron line instead. **Next** shows the next three times. Schedules use this device's local time.
- **Event**: choose the **App** and the **Event**, for example `camera` and `motion_begin`. If the app isn't listed, choose **Another app…** and type both names. **Only when** limits it to events whose data fields equal the values you give.
- **Webhook**: save the automation to get its **URL** and token. The token appears once, just after you save, so copy it then. **Regenerate token** makes a new one, and callers using the old one stop working. **Also accept GET** is for services that can only open a link; the token then travels in the link.
- **Manual**: it runs only when you press **Run**.

### Run the whole automation

Press **Run** next to **Active** in the editor. When a step can change something or reach someone, a heads-up lists those steps first (**Before it runs**); press **Run** there, or check **Don't ask again for this automation**. Automations saves first, then runs every step for real. For a webhook or event trigger the button says **Run…**: **Run with an example** opens on the right, filled in from the last real message or event, as fields or as JSON, with the steps that will do real things under **Then, for real**. Only the start is an example; the steps still do what they do. The run opens on the right. Because you're watching it, a failure raises no alert and doesn't start the automation that runs on failure.

**Save** is at the top right, in the header. ⋯ next to the name has **Duplicate** and **Delete automation…**. **Automations** at the top left goes back to the list.

### Turn it on, run it now, copy or delete it

In the **All** list:

- The **Active** switch in each row turns an automation on or off at once.
- **Search automations** at the right of the heading finds an automation by name; `/` goes there.
- ⋯ has **Run** (**Run…** for a webhook or event trigger, which asks for an example message first), **Edit**, **Duplicate** and **Delete automation…**. **Run** works even when the automation is off. A run started here raises an alert if it fails. A copy is named "*name* (copy)" and is turned off. **Delete automation…** opens a box under the row: type the automation's name, then press **Delete automation** to delete it and its run history.

Many actions answer with a short message at the bottom, such as "Daily backup saved." or "Duplicated as …". If an action fails, the message usually gives the reason.

### See past runs

The **Runs** tab lists every run, newest first. Filter by automation or status, search by name, and press **Load more** for older ones. The list updates by itself. Once someone else has run one, a **By** column says who: "you", a person's name or a device's name.

The **Trigger** column says how each run started: **run**, **run · example**, **run up to 2**, or the trigger (**schedule**, **webhook**, **event**, **on_failure**). Click a run to open it on the right: its status, start time, duration, trigger and each step. Click a step to see its **Input**, **Output** and any error. While a script runs, its **Live output** appears. **Full log** shows a script's whole output.

- **Cancel** stops a run after the current step. A running script is stopped at once, with every program it started. A queued run doesn't start.
- **Retry** starts a new run with the same trigger data. The new run shows **Retry of** with a link to the old one.

### Save passwords and tokens

The **Credentials** tab keeps secrets for your steps.

1. Press **Add credential** at the top right.
2. Type a **Name** (lowercase letters, digits and `_`, up to 48), choose a **Kind**, and paste the **Value**. The eye button shows what you typed.
3. Press **Save**.

A step uses it as `{{secret:name}}`, or you choose it with **{ }**. Once you save a value, Automations never shows it again. **Replace value** (in the row's ⋯) sets a new one. **Used by** shows which steps and connections use it. Hold the mouse over it, or reach it with Tab, for the list. Each name in the list is a link, and Escape closes the list. **Delete credential…** opens a box under the row where you type its name; for one that is in use it names what uses it, because those steps fail until they use another one.

### Connect an MCP server

MCP is a standard way for a program or a web service to offer "tools" that other programs can call. The **Connections** tab lists your MCP servers.

1. Press **Add server** at the top right. It opens on the right. Give it a **Name**.
2. Choose how it runs:
   - **Remote server**: a **URL**, and a **Sign-in**: **None**, **Bearer token**, **Header** (both use a credential) or **OAuth**.
   - **Local program**: a **Command**, its **Arguments** (one per line), an optional **Working folder** and an **Environment** whose values come from credentials. A local program runs with Newbound's permissions, so add only programs you trust.
3. Press **Add server**. Automations connects at once.

Click a server's row to see its tools. For an OAuth server, press **Sign in**: the provider's page opens in a new tab, and the tokens go into Credentials. ⋯ has **Connect** or **Reconnect**, **Sign in**, **Edit** and **Remove server…**.

### Links and the keyboard

Each tab has its own address, for example `/automations/index.html#runs`, so you can bookmark it. `#new` opens the start screen, `#edit/` followed by an automation's id opens that automation, `#q=` followed by words fills in the search, and `#help` opens the help on the right. The browser's **Back** and **Forward** buttons move between them.

With the keyboard:

- Tab to a row in **Automations**, **Runs** or **Connections** and press Enter or Space to open it.
- In a ⋯ menu, ↑ and ↓ move, Enter chooses and Escape closes.
- `/` goes to the page's search.
- Escape also closes the **{ }** picker, the **Add step** menu, a popover and the drawer on the right.
- In a field with a **{ }** button, Ctrl+Space opens the picker. ⌘+Space works too, if your system doesn't use it for something else.
- In a code box, such as **Script** or a JSON field, Tab types two spaces. Shift+Tab moves to the field before.

### Show details

**Show details** in the header is Newbound's one switch for every app. It adds ⓘ buttons next to the automation, its steps, its fields, the list's names, a run and the example, and a short explanation under each field. The technical names (IDs, `enabled`, `trigger`, `steps`, the names used in `{{…}}` references) are in the ⓘ buttons, each with Copy, not next to the words on the page. Under each step field it shows **Why**, **Last run** (the value the last run used) and **Saved as**. Rules a value must follow are always shown. This browser remembers the switch, and popovers and drawers follow it. On a phone it's in the You menu.

## Features

The list

- `AUTO-01` The **All** tab lists every automation with a sentence saying what it does, its **Trigger**, **Last run**, **Next run** and an **Active** switch.
- `AUTO-02` The **Active** switch turns an automation on or off at once. When it's off, its schedule, event and webhook don't start runs. If that fails, it flips back and says why under it.
- `AUTO-03` ⋯ → **Run** starts a run, even when the automation is off, and says so at the bottom with **View** to show it. Steps that do something real are listed first (`AUTO-53`). For a webhook or event trigger, **Run…** asks for an example message first (`AUTO-54`).
- `AUTO-04` **Duplicate** makes a copy named "*name* (copy)", turned off.
- `AUTO-05` **Delete automation…** opens a box under the row (or the name, in the editor): type the automation's name, then **Delete automation** deletes it and its run history. Escape or **Cancel** puts it away. A run of it that is still going stops: a waiting one never starts, a running one ends after its current step (a running script at once).
- `AUTO-06` When Automations can't use an automation's trigger, the row shows the reason in red under the name.

Starting out

- `AUTO-07` **New automation** opens **What should happen?**, a sentence where you choose a moment and something to do. The result opens in the simple view.
- `AUTO-08` Six recipes open as sentences with blanks. **Save** and **Run** wait until every blank is filled.
- `AUTO-09` The backup recipe with "post to a chat if it fails" also saves a second automation that posts the failure, and starts it when the backup fails.
- `AUTO-10` The folder browser starts at **Places** and leaves out hidden folders. A folder this machine doesn't allow says so.
- `AUTO-11` With no other machine connected, **Tell me when a machine goes offline** says "No other machines yet. Connect one in the Peers app first." and can't be saved.
- `AUTO-12` **Open the full editor** and **Simple view** switch views, and each automation remembers its view in this browser.

The editor

- `AUTO-13` The editor shows the same sentence as the list, and updates it as you edit.
- `AUTO-14` **Add step** groups steps by goal and offers **Build your own:** **Command**, **Script**, **HTTP request** and **MCP tool**. A step that can't be used here is gray and says why.
- `AUTO-15` A step's **Options** set its **Machine**, **Retries** (waiting 2, 4, 8… seconds between tries), **Timeout, seconds**, **Only if** and **May fail without stopping the run**.
- `AUTO-16` The **{ }** picker inserts a reference to trigger data, an earlier step's output, the run or a credential, and shows the last value of each.
- `AUTO-17` **Save** checks the whole automation. Problems appear in a box at the top and on each step, with a link to the step.
- `AUTO-18` Leaving an editor with unsaved changes shows a banner under the header, "*name* has unsaved changes.", with **Keep editing** and **Discard changes**.
- `AUTO-19` **Show details** adds ⓘ buttons (which hold the technical names) and explanations, and **Why**, **Last run** and **Saved as** under each step field. Credentials appear there as `••••(name)`.
- `AUTO-50` In a code box, such as **Script** or a JSON field, Tab types two spaces, and the box grows with its text, up to 20 lines.
- `AUTO-51` A list of names and values refuses to rename an entry to a name that's already there.

Triggers

- `AUTO-20` A **Schedule** repeats every *n* minutes, hours, days or weeks (days and weeks at a time of day), or follows a cron line, in this device's local time. **Next** shows the next three times.
- `AUTO-21` An **Event** trigger starts a run when the chosen app fires the chosen event, and **Only when** limits it to events whose data matches.
- `AUTO-22` A **Webhook** trigger gives a URL and a token. The token is shown once, after you save. **Regenerate token** replaces it.
- `AUTO-23` A webhook call with a wrong token, an unknown id, a method that isn't allowed, or to an automation that is off gets the same "Not found" answer. A body over 1 MB is refused.

Steps

- `AUTO-24` A **Command** step runs any command on this device, chosen from a searchable list, with a form for its parameters. It runs with the permissions of the person who last saved the automation.
- `AUTO-25` A **Script** step runs a shell or Python script on the machine you choose, with the shells that machine has, a working folder, a timeout and environment variables.
- `AUTO-26` An **HTTP request** step sends GET, POST, PUT, PATCH, DELETE or HEAD with headers, query and a JSON, form or text body. It fails on a status outside 200 to 299, or outside the **Expected status codes** you list.
- `AUTO-27` An **MCP tool** step calls a tool on a server from **Connections**, with a form built from the tool's own description. If the tool changes, the step fails until you check it and save again.
- `AUTO-28` **Only continue if…** stops the run, as OK, when its value is false, 0, null, empty or "false".
- `AUTO-29` Ready-made steps zip a folder, list a folder, check disk space, check whether a machine is online and check a website. Each answers both ways (for example **Is up** and **Is down**), so a condition can test either.
- `AUTO-30` A step can run on another machine. Its credentials go there only for that step, over the encrypted peer link.

Running

- `AUTO-31` **Run up to here** runs the steps up to that one, for real, and shows the result in the step, with **Use**, **Simple**, **Raw** and **Open the run**.
- `AUTO-32` **Run** saves, asks for an example message for webhook and event triggers (**Run…**), runs every step for real, and opens the run labeled **run** or **run · example**.
- `AUTO-33` If a run starts while the last one is still going, it's skipped, or queued when you choose **Queue it (at most 10)**.
- `AUTO-34` **On failure, start** runs another automation when this one fails, with the failed run, the automation and the error as its data. A chain of these stops after 3.
- `AUTO-35` A failed run raises a Newbound alert "*name* failed" with a link to the run. Runs started from the editor (**Run**, **Run up to here**) don't: you're watching them.
- `AUTO-36` If Newbound stops during a run, the next start marks the run failed ("Newbound stopped during this run.") and stops the scripts it left running, when it can tell for certain they are its own.

Runs

- `AUTO-37` **Runs** lists every run, newest first, 50 at a time, with filters by automation and status, and updates live.
- `AUTO-38` A run shows each step's input, output and error, a script's live output while it runs, and its **Full log**.
- `AUTO-39` **Cancel** stops a run after the current step, or a running script at once with everything it started.
- `AUTO-40` **Retry** starts a new run with the same trigger data, linked to the old one.
- `AUTO-41` The newest 200 runs of each automation are kept.

Credentials and connections

- `AUTO-42` **Add credential** saves a secret encrypted on this device. Automations never shows the value again. **Replace value** sets a new one.
- `AUTO-43` A credential's value is masked as `••••(name)` in every run, log and live output, and **Used by** lists what uses it. Deleting one that is in use names what uses it, in the same box where you type its name.
- `AUTO-44` **Connections** adds MCP servers, remote (with no sign-in, a token, a header or OAuth) or a local program, and lists each server's status and tools.
- `AUTO-49` Holding the mouse over a **Used by** value, or reaching it with Tab, lists the automations and connections that use the credential. Escape closes the list.
- `AUTO-45` Only admins can use Automations. Anyone else is sent to the sign-in page.

Getting around

- `AUTO-46` Each tab and the editor have their own address, and **Back** and **Forward** move between them.
- `AUTO-47` With the keyboard, Enter or Space opens a row, the arrow keys move through a ⋯ menu, Escape closes the open picker, menu, popover or drawer, `/` goes to the page's search, and Ctrl+Space opens the **{ }** picker.
- `AUTO-48` Actions such as **Save**, **Duplicate** and **Retry** answer with a short message.
- `AUTO-52` This browser remembers the **Show details** switch, for every app.
- `AUTO-53` Before **Run** or **Run up to here** runs steps that can change something or reach someone, a heads-up lists them. Steps that only look or fetch aren't listed. **Don't ask again for this automation** holds until one of the listed steps changes; then it asks again and marks that step "changed".
- `AUTO-54` **Run…** opens **Run with an example** on the right: the example as fields or as JSON (**Fields** · **JSON**), filled in from the last real one, and **Then, for real**, the steps that will do something real.
- `AUTO-55` **Search automations** (on **All**) and **Search runs** (on **Runs**) look by name. `/` goes there, and the address `#q=…` fills it in.
- `AUTO-56` **Runs** has a **By** column once someone else has run one: "you", a person's name or a device's name.

## Your data

- Everything stays on this device, in `runtime/automations` in the Newbound folder: your automations, their runs and logs, your credentials and your MCP servers.
- Credentials are encrypted. The key is in this computer's keychain when it has one that works, otherwise in a file only Newbound's account can read. The **Credentials** tab says which.
- Data leaves the device only when a step sends it: an HTTP request or website check goes to the address you gave, an MCP tool call goes to its server, and a step on another machine goes there over the encrypted peer link. A webhook brings data in from the program that calls it.
- Automations works offline and needs no AI. Nothing in it uses an outside service unless a step does.

## What it doesn't do yet

- It isn't released. Install it only on a test device for now.
- A schedule time that passes while Newbound is stopped doesn't run later. The next run is the next time after Newbound starts.
- Schedules use this device's local time. There are no time zones.
- At most 16 different app events can be watched at once.
- The event list shows only events it can find in the apps' code. Some apps' events have to be typed by hand with **Another app…**.
- The newest 200 runs of each automation are kept. There is no button to change that or to delete one run.
- The editor has no field for a description.
- Escape doesn't close the two lists under **What should happen?**. Click the same blank again to close one.
- In a code box, Tab can't move to the next field, because it types spaces.
- A step on another machine needs that machine connected through Peers, with Automations installed and the `admin` group given to this device.
- **Post to a chat** works with chats that accept a webhook address. There is no notification step.
- It hasn't been tested on macOS's Keychain, on Windows or on a Raspberry Pi. See [security.md](security.md).

## If something goes wrong

| What you see | What to do |
|---|---|
| "Fill in the 2 blanks first." (or "Fill in this blank first.") | You pressed **Save** or **Run** with blanks left. Each empty blank has a red edge and the keyboard is on the first one. The line under the sentence counts what's left. |
| Red text under an automation in the list | Automations can't use its trigger. Open it and fix the trigger, for example a cron line that never matches, or more than 16 app events in use. |
| "… is offline: this device has no connection to it right now." | Connect that machine in Peers, then retry the run. |
| "… doesn't have automations. Install it there first." | Install Automations on that machine. |
| "… refused: …" on a step that runs on another machine | On that machine, open Security → Connected devices and give this device the `admin` group. |
| "There is no secret named … in the vault." | Add a credential with that name, or change the step to use another one. |
| "… changed since this automation was saved." | The MCP tool changed on its server. Open the automation, check the step's fields, and save. |
| A program calling your webhook gets "Not found" | Check the id and the token, that the automation is on, and that the call is POST or PUT (GET only with **Also accept GET**). |
| A script that uses `sudo` fails with "a password is required" | Allow that one command without a password. In a script step, open **Running a command that needs admin rights**, or see [scripts.md](scripts.md). |
| "Another run of this automation (…) was still running." | The run was skipped. Set **If it's already running** to **Queue it (at most 10)**, or make the schedule less frequent. |
| Saving or using a credential fails with a message about the keychain | Unlock the keychain or sign in to the computer's desktop, then try again. Automations doesn't make a new key, because that would lose every saved secret. |
| "Newbound stopped during this run." | Newbound restarted while it ran. Press **Retry**. |
