<script lang="ts">
  import { icons } from "./lib/places";
  import { friendlyError } from "./lib/errors";
  // The popover (D62, laid out like Maillet): head with the views "In view" and "Ideas", quick entry (1.6),
  // notices, then for the open view the card in focus (1.7) and the list behind it, the feedback line and
  // the status bar. The coffee break is a view of its own; the workspace (Ctrl+E) lies over it all.
  import { onMount, tick } from "svelte";
  import {
    act,
    hidePopover,
    inTauri,
    loadSnapshot,
    openAll,
    openResource,
    restoreBackup,
    undo,
    watchAi,
    watchCapture,
    watchChanged,
    watchHidden,
    watchShown,
    watchDrop,
    watchSettings,
    getSettings,
    openSettings,
    setAutostart,
    syncActivity,
    watchSyncActivity,
    setPinned,
    setWide,
    type DropEvent,
  } from "./lib/backend";
  import { Coffee, TriangleAlert } from "@lucide/svelte";
  import PauseView from "./lib/ui/PauseView.svelte";
  import { setLang, systemLang, t } from "./lib/i18n";
  import { appearanceOf, applyAppearance } from "./lib/theme";
  import { MANY_IN_FOCUS } from "./lib/queue";
  import { hideToast, showToast, type ToastMessage } from "./lib/toast.svelte";
  import { aiText } from "./lib/ai";
  import type { Follow } from "./lib/finish";
  import type { Act, Item, SearchScope, Snapshot, SyncRunProblem } from "./lib/types";
  import { runText } from "./lib/sync";
  import Notice from "./lib/ui/Notice.svelte";
  import DensitySwitch from "./lib/ui/DensitySwitch.svelte";
  import { confirmHint, hints } from "./lib/view.svelte";
  import ElaborateView from "./lib/ui/ElaborateView.svelte";
  import QuickEntry from "./lib/ui/QuickEntry.svelte";
  import SettingsView from "./lib/ui/SettingsView.svelte";
  import SearchView from "./lib/ui/SearchView.svelte";
  import Queue from "./lib/ui/Queue.svelte";
  import Tabs from "./lib/ui/Tabs.svelte";
  import Toast from "./lib/ui/Toast.svelte";
  import WelcomeCard from "./lib/ui/WelcomeCard.svelte";
  import WorkCard from "./lib/ui/WorkCard.svelte";

  let snapshot = $state<Snapshot | null>(null);
  let wayland = $state(false);
  let copiedToggle = $state(false);
  let view = $state("focus");
  let searching = $state(false);
  let settings = $state(false);
  /** Pinned: the popover stays when another window gets the focus (D37). */
  let pinned = $state(false);
  function togglePin() {
    pinned = !pinned;
    void setPinned(pinned);
  }
  /** The item being elaborated (plan 2.4), or null. */
  let elab = $state<string | null>(null);
  const preview = !inTauri();

  const items = $derived(snapshot?.items ?? []);
  /** The first entry with a conflict copy, for the one-time hint (INHALT 4.8). */
  const conflicted = $derived(items.find((i) => i.conflict && i.state !== "done"));
  const doneToday = $derived(snapshot?.done_today ?? 0);
  const focus = $derived(items.filter((i) => i.state === "focus").sort((a, b) => a.order - b.order));
  const ideas = $derived(items.filter((i) => i.state === "idea").sort((a, b) => a.order - b.order));
  /** The list of the open view: the card shows its first entry, the lines the rest (D62). */
  const list = $derived(view === "idea" ? ideas : focus);
  const tabs = $derived([
    { id: "focus", label: t("In view"), count: focus.length, icon: icons.view },
    { id: "idea", label: t("Ideas"), icon: icons.idea },
  ]);
  /** The coffee break (D62): a view of this window only, nothing is stopped or measured. */
  let pausing = $state(false);
  function togglePause() {
    pausing = !pausing;
    if (pausing) {
      view = "focus";
      settings = false;
      elab = null;
      searching = false;
    } else void tick().then(() => quick.focus());
  }

  let quick: QuickEntry;
  let queue = $state<Queue>();

  /** The filter the search opens with: "Done today" leads to the finished ones. */
  let searchScope = $state<SearchScope>("all");
  function openSearch(scope: SearchScope = "all") {
    settings = false;
    searchScope = scope;
    searching = true;
  }
  function openElab(id: string | null | undefined) {
    if (!id) return;
    settings = false;
    searching = false;
    elab = id;
  }
  function closeElab() {
    elab = null;
    void tick().then(() => quick.focus());
  }
  // The elaboration of a done item (a search hit): the snapshot leaves done items out, so ask for
  // this one. Once per id, so an item that is gone does not cause a reload loop.
  let included: string | null = null;
  $effect(() => {
    if (elab && elab !== included && !items.some((i) => i.id === elab)) {
      included = elab;
      void reload();
    }
  });
  // The popover is twice as wide while elaborating.
  const wide = $derived(elab !== null);
  $effect(() => {
    void setWide(wide);
  });
  /** Ctrl+E: the selected or hovered line, else the card of the open view. */
  const elabTarget = () => queue?.target() ?? list[0]?.id;
  function closeSettings() {
    settings = false;
    void tick().then(() => quick.focus());
  }
  function closeSearch() {
    searching = false;
    void tick().then(() => quick.focus());
  }
  function selectTab(id: string) {
    view = id;
    pausing = false;
    settings = false;
    elab = null;
    if (searching) closeSearch();
  }

  const reload = () => loadSnapshot(elab).then((s) => (snapshot = s));

  onMount(() => {
    void reload();
    void getSettings().then((s) => (wayland = s.wayland));
    quick.focus();
    const shown = () => {
      void reload();
      quick.focus();
    };
    // Hidden while elaborating or in the settings: the next opening is the normal popover again.
    const hidden = () => {
      elab = null;
      settings = false;
      pinned = false;
    };
    void refreshSync();
    const stops = [
      watchSyncActivity(() => void refreshSync()),
      watchShown(shown),
      watchHidden(hidden),
      watchChanged(reload),
      watchCapture(() => quick.focus()),
      watchDrop(onDrop),
      watchAi((change) => showToast({ badge: t("AI"), text: aiText(change), undo: () => void undoLast() })),
      // The settings window changed language or look: show it here at once (D40)
      watchSettings(
        () =>
          void getSettings().then((s) => {
            setLang(s.language === "auto" ? systemLang() : s.language);
            applyAppearance(appearanceOf(s.appearance));
          }),
      ),
    ];
    return () => stops.forEach((stop) => void stop.then((f) => f()));
  });

  /** Why the last sync round failed, for the hint in the status bar (T37); null while it works. */
  let syncError = $state<SyncRunProblem | null>(null);
  /** When the last sync round went through, for the status line of the workspace. */
  let lastSync = $state<string | null>(null);
  async function refreshSync() {
    try {
      const a = await syncActivity();
      syncError = a.error?.kind ?? null;
      lastSync = a.last_ok;
    } catch {
      syncError = null;
    }
  }
  function openSyncSettings() {
    if (inTauri()) void openSettings("sync");
    else settings = true;
  }

  async function finishWelcome(enableAutostart: boolean) {
    confirmHint("welcome");
    if (enableAutostart) {
      try {
        await setAutostart(true);
      } catch {
        // Autostart failure is non-fatal during onboarding; user can toggle it in settings.
      }
    }
  }

  async function copyToggleCmd() {
    try {
      await navigator.clipboard.writeText("tasqlet --toggle");
      copiedToggle = true;
      setTimeout(() => (copiedToggle = false), 2000);
    } catch {
      // Clipboard unavailable.
    }
  }

  /** Whether a text field has the focus: then keys and pasting belong to it. */
  const typing = (target: EventTarget | null) =>
    target instanceof HTMLElement && (target.isContentEditable || ["INPUT", "TEXTAREA"].includes(target.tagName));

  /**
   * The quick entry has the focus whenever the popover opens. While it is empty it has nothing of its
   * own to undo, so Ctrl+Z means the last change there too.
   */
  const emptyQuick = (target: EventTarget | null) =>
    target instanceof HTMLTextAreaElement && target.dataset.quick !== undefined && target.value === "";

  async function undoLast() {
    endMoment();
    try {
      await undo();
      // A finished task comes back from the right, where it went.
      if (lastFinished) {
        restored = lastFinished;
        setTimeout(() => (restored = null), 400);
        lastFinished = null;
      }
      showToast({ text: t("Undone") });
    } catch {
      showToast({ text: t("Nothing to undo") });
    }
  }

  // Pasting with no text field focused: onto the selected line of the queue a link, file or mail becomes
  // its resource; otherwise the text goes into the quick entry (docs/KONZEPT.md 3.2, 6.6).
  async function onPaste(e: ClipboardEvent) {
    if (typing(e.target)) return;
    const text = e.clipboardData?.getData("text")?.trim();
    if (!text) return;
    e.preventDefault();
    // A line under the pointer or selected, else the work card under the pointer.
    const id = queue?.target() ?? (document.querySelector(".card:hover") ? list[0]?.id : undefined);
    if (id) {
      try {
        await act({ kind: "add_resource", id, target: text });
        showToast({ text: t("Added as resource"), undo: () => void undoLast() });
        return;
      } catch {
        // No link, file or mail: fall through to the quick entry.
      }
    }
    quick.setText(text);
  }

  // Dropping files or links (plan 2.5): onto an entry they become its resources, elsewhere they go
  // into the quick entry (D37). While dragging, the entry under the pointer is outlined.
  let dropOver: Element | null = null;
  function markDrop(el: Element | null) {
    if (el === dropOver) return;
    dropOver?.classList.remove("drop-over");
    el?.classList.add("drop-over");
    dropOver = el;
  }
  const dropTarget = (x: number, y: number) => document.elementFromPoint(x, y)?.closest("[data-drop]") ?? null;
  /** A path with spaces as a `file://` link, as the quick entry reads words. */
  const asWord = (target: string) =>
    target.startsWith("/") && /\s/.test(target)
      ? "file://" + target.split("/").map(encodeURIComponent).join("/")
      : target;
  async function onDrop(e: DropEvent) {
    if (e.type === "leave") return markDrop(null);
    const el = dropTarget(e.x, e.y);
    if (e.type === "over") return markDrop(el);
    markDrop(null);
    const id = el?.getAttribute("data-drop");
    let added = 0;
    if (id) {
      for (const target of e.targets) {
        try {
          await act({ kind: "add_resource", id, target });
          added++;
        } catch {
          // Already there, or no link, file or mail.
        }
      }
    }
    if (added) {
      showToast({
        text: added === 1 ? t("Added as resource") : t("{n} added as resources", { n: added }),
        undo: async () => {
          for (let i = 0; i < added; i++) await undo().catch(() => {});
          showToast({ text: t("Undone") });
        },
      });
    } else if (e.targets.length) {
      settings = false;
      elab = null;
      if (searching) searching = false;
      await tick();
      quick.setText(e.targets.map(asWord).join(" "));
    }
  }

  /** Carries out a change from the work card; with a message it is shown, with "Undo". */
  async function run(change: Act, message?: string, follow?: Follow): Promise<boolean> {
    // Finishing the task in view is a moment (docs/Review.md R7). The core changes at once; the
    // sequence is only what is drawn, and any key or click ends it.
    const finishing = change.kind === "finish" && !elab && list[0]?.id === change.id ? list[0] : null;
    const card = finishing ? document.querySelector<HTMLElement>(".body .card") : null;
    // Before the change, or the next card would show for a frame when the data arrive.
    if (finishing) beginMoment(finishing, (card?.offsetHeight ?? 190) + 28);
    try {
      await act(change);
    } catch (e) {
      if (finishing) endMoment();
      showToast({ text: failure(change, e) });
      return false;
    }
    lastFinished = change.kind === "finish" ? change.id : null;
    if (message) {
      const toast: ToastMessage = { text: message, undo: () => void undoLast() };
      if (follow) toast.more = { label: follow.label, run: () => void run(follow.change, follow.message) };
      if (finishing && moment) moment.toast = toast;
      else showToast(toast);
    } else if (change.kind !== "set_note") {
      // A silent step for undo: the "Undo" of an earlier message would now take this one back.
      hideToast();
    }
    return true;
  }

  // --- the moment of finishing (R7): ✓ fills (0 ms), the card glides right (180 ms), rest with the place
  // empty and the message (480 ms), the next entry rises into focus (1000 ms). Nothing starts by itself (D4).
  type Moment = { item: Item; phase: "glide" | "rest" | "rise"; height: number; toast: ToastMessage | null };
  let moment = $state<Moment | null>(null);
  let momentTimers: ReturnType<typeof setTimeout>[] = [];
  /** The task just finished, to bring its card back from the right on "Undo". */
  let lastFinished: string | null = null;
  let restored = $state<string | null>(null);

  function beginMoment(item: Item, height: number) {
    endMoment();
    moment = { item, phase: "glide", height, toast: null };
    const to = (phase: Moment["phase"]) => () => {
      if (!moment) return;
      moment.phase = phase;
      if (phase === "rest") flushMomentToast();
    };
    momentTimers = [setTimeout(to("rest"), 480), setTimeout(to("rise"), 1000), setTimeout(endMoment, 1250)];
  }
  function flushMomentToast() {
    if (moment?.toast) showToast(moment.toast);
    if (moment) moment.toast = null;
  }
  /** Ends the sequence at once, in its end state; the message appears if it has not yet. */
  function endMoment() {
    momentTimers.forEach(clearTimeout);
    momentTimers = [];
    flushMomentToast();
    moment = null;
  }
  /** What stays where it was while the place of the card is empty. */
  const holding = $derived(moment !== null && moment.phase !== "rise");
  /** The lines: without the finished entry, which is still in the data until the core has answered. */
  const queued = $derived(holding ? list.filter((i) => i.id !== moment?.item.id) : list.slice(1));

  /** Opens a resource (or all of a task's), then leaves the way: the popover hides, the chips re-rank. */
  async function openFor(id: string, resource: string | null) {
    try {
      await (resource ? openResource(id, resource) : openAll(id));
    } catch (e) {
      showToast({ text: t("Could not open: {error}", { error: friendlyError(e) }) });
      return;
    }
    void reload();
    void hidePopover();
  }

  /** What went wrong, in words for the user. */
  function failure(change: Act, e: unknown): string {
    if (change.kind === "add_resource") return t("That is no link, file or mail");
    return t("Not possible: {error}", { error: friendlyError(e) });
  }

  async function restore() {
    try {
      await restoreBackup();
      showToast({ text: t("Restored the previous version") });
      await reload();
    } catch (e) {
      showToast({ text: t("Restoring failed: {error}", { error: friendlyError(e) }) });
    }
  }

  function onKey(e: KeyboardEvent) {
    // Any key ends the sequence of finishing, and is then taken as usual (R7).
    if (moment) endMoment();
    // Alt+1 … Alt+9: the n-th resource of the current task, whatever has the focus (6.6).
    if (e.altKey && !e.ctrlKey && !e.shiftKey && /^Digit[1-9]$/.test(e.code) && focus[0]) {
      e.preventDefault();
      const digit = Number(e.code.slice(5));
      const found = focus[0].resources.find((r) => r.digit === digit);
      if (found) void openFor(focus[0].id, found.id);
      return;
    }
    const ctrl = e.ctrlKey && !e.altKey && !e.metaKey;
    // Ctrl+1, Ctrl+2: the tabs; Ctrl+Tab and Ctrl+Shift+Tab go round them.
    if (ctrl && !e.shiftKey && /^Digit[1-2]$/.test(e.code)) {
      e.preventDefault();
      selectTab(tabs[Number(e.code.slice(5)) - 1].id);
      return;
    }
    if (ctrl && e.key === "Tab") {
      e.preventDefault();
      const at = tabs.findIndex((tab) => tab.id === view);
      selectTab(tabs[(at + (e.shiftKey ? tabs.length - 1 : 1)) % tabs.length].id);
      return;
    }
    // Ctrl+P: a coffee break, pressed again it goes on. Ctrl+O: all resources of the current task.
    // Ctrl+L: into the quick entry, from wherever.
    if (ctrl && !e.shiftKey && e.code === "KeyP") {
      e.preventDefault();
      togglePause();
      return;
    }
    if (ctrl && !e.shiftKey && e.code === "KeyO") {
      e.preventDefault();
      if (focus[0]?.resources.length) void openFor(focus[0].id, null);
      else showToast({ text: t("The current task has no resources") });
      return;
    }
    if (ctrl && !e.shiftKey && e.code === "KeyL") {
      e.preventDefault();
      pausing = false;
      settings = false;
      elab = null;
      if (searching) closeSearch();
      else void tick().then(() => quick.focus());
      return;
    }
    // Ctrl+F opens the search, Esc closes it before it closes the popover (6.6).
    if (e.ctrlKey && !e.shiftKey && !e.altKey && e.key.toLowerCase() === "f") {
      e.preventDefault();
      openSearch();
    } else if (e.ctrlKey && !e.shiftKey && !e.altKey && e.key.toLowerCase() === "e") {
      e.preventDefault();
      if (elab) closeElab();
      else openElab(elabTarget());
    } else if (e.key === "Escape") {
      if (settings) closeSettings();
      else if (elab) closeElab();
      else if (searching) closeSearch();
      else void hidePopover();
    } else if (e.ctrlKey && !e.shiftKey && e.key.toLowerCase() === "z" && (!typing(e.target) || emptyQuick(e.target))) {
      e.preventDefault();
      void undoLast();
    }
  }
</script>

<svelte:window onkeydown={onKey} onpointerdown={() => moment && endMoment()} onpaste={onPaste} />

<div class="stage" class:preview>
  <div class="pop" class:wide>
    <Tabs
      {tabs}
      active={searching || settings ? "" : view}
      onselect={selectTab}
      onsearch={() => (searching ? closeSearch() : openSearch())}
      {searching}
      {pinned}
      onpin={togglePin}
      {pausing}
      onpause={togglePause}
      working={!!elab}
      onwork={() => (elab ? closeElab() : openElab(elabTarget() ?? items.find((i) => i.state !== "done")?.id))}
      onsettings={() => {
        searching = false;
        // In the app the settings are a window of their own; the browser preview shows them here
        if (inTauri()) void openSettings();
        else settings = true;
      }}
    />
    <QuickEntry bind:this={quick} ondown={() => queue?.enter()} />

    {#if snapshot?.tray_missing && !hints.tray}
      <Notice
        title={t("No room in the tray?")}
        text={t(
          "Your desktop currently shows no tray icons (on GNOME, the “AppIndicator” extension helps). Until then, open Tasqlet from the app menu or via a shortcut.",
        )}
        action={copiedToggle ? t("✓ Copied") : t("Copy command (tasqlet --toggle)")}
        onaction={() => void copyToggleCmd()}
        dismiss={t("Got it")}
        ondismiss={() => confirmHint("tray")}
      />
    {/if}
    {#if !hints.welcome && !searching && !pausing && !settings}
      <div class="welcome-wrap">
        <WelcomeCard
          {wayland}
          onfinish={(enable) => void finishWelcome(enable)}
          onopenSettings={() => {
            confirmHint("welcome");
            if (inTauri()) void openSettings();
            else settings = true;
          }}
        />
      </div>
    {/if}
    {#if conflicted && !hints.conflict}
      <Notice
        title={t("Conflict copy in “{title}”", { title: conflicted.shown_title || conflicted.title || t("Untitled") })}
        text={t(
          "Two devices changed this description at the same time. Nothing is lost: the newer text stays on top, the other one follows below the line “--- Konflikt vom … ---”. Keep what you need and delete that line and the text below it. This hint comes only once.",
        )}
        action={t("Show")}
        onaction={() => {
          confirmHint("conflict");
          openElab(conflicted.id);
        }}
        dismiss={t("Got it")}
        ondismiss={() => confirmHint("conflict")}
      />
    {/if}
    {#if snapshot?.load_error}
      <Notice
        warn
        title={t("The data could not be loaded")}
        text={`${snapshot.load_error.message} ${t("Tasqlet is read-only and changes nothing on disk.")}`}
        action={snapshot.load_error.backup ? t("Restore the previous version") : undefined}
        onaction={restore}
      />
    {/if}

    <div class="body">
      {#if searching}
        <SearchView
          version={snapshot}
          {run}
          open={(id, resource) => void openFor(id, resource)}
          onclose={closeSearch}
          initialScope={searchScope}
        />
      {:else if pausing}
        <PauseView onresume={togglePause} />
      {:else}
        {#if holding && moment}
          {#if moment.phase === "glide"}
            <div class="glide" inert>
              <WorkCard item={moment.item} finished {run} open={() => {}} openAll={() => {}} onelaborate={() => {}} />
            </div>
          {:else}
            <div class="rest" style:height="{moment.height}px"></div>
          {/if}
        {:else if list.length === 0}
          <div class="empty">
            {#if view === "idea"}
              <p class="serif"><b>{t("No ideas yet.")}</b></p>
              <p>{t("Alt ⏎ in the quick entry saves a thought as idea.")}</p>
            {:else}
              <p class="serif"><b>{t("Nothing pressing today.")}</b></p>
              {#if doneToday > 0}<p class="today-n">{t("{n} done", { n: doneToday })}</p>{/if}
              <p>{t("Ctrl ⇧ ⏎ in the quick entry puts a task into focus.")}</p>
            {/if}
          </div>
        {:else}
          <div class:rise={moment !== null} class:from-right={restored === list[0].id}>
            {#key list[0].id}
              <WorkCard
                item={list[0]}
                count={list.length}
                {run}
                open={(resource) => void openFor(list[0].id, resource)}
                openAll={() => void openFor(list[0].id, null)}
                onelaborate={() => openElab(list[0].id)}
              />
            {/key}
          </div>
        {/if}
        {#if queued.length}
          <div class="head">
            {view === "idea" ? t("More ideas") : t("Then")}<span class="n">{queued.length}</span>
            <span class="grow"></span>
            <DensitySwitch />
          </div>
          <Queue
            bind:this={queue}
            items={queued}
            label={view === "idea" ? t("More ideas") : t("Then")}
            {run}
            open={(id, resource) => void openFor(id, resource)}
            onup={() => quick.focus()}
            onelaborate={openElab}
          />
          {#if view !== "idea" && focus.length >= MANY_IN_FOCUS}
            <p class="quiet">{t("Is all of this urgent?")}</p>
          {/if}
        {/if}
      {/if}
    </div>

    {#if elab}
      <div class="overlay elab">
        <ElaborateView
          {items}
          id={elab}
          {run}
          open={(id, resource) => void openFor(id, resource)}
          onpick={(id) => (elab = id)}
          onclose={closeElab}
          {lastSync}
        />
      </div>
    {/if}

    {#if settings}
      <div class="overlay">
        <SettingsView onclose={closeSettings} />
      </div>
    {/if}

    <!-- Status bar (D41, kit K9): the state of the app on the left, the Esc hint on the right -->
    <footer class="sx-chrome">
      <span class="state" class:warn={snapshot?.load_error}>
        {#if preview}
          {t("Browser preview with sample data")}
        {:else if snapshot?.load_error}
          <TriangleAlert size={13} />{t("Read-only")}
        {:else if pausing}
          <Coffee size={13} />{t("On a break")}
        {:else if doneToday > 0}
          <!-- Confirms, does not evaluate (D57): no goal, no comparison, nothing at zero. -->
          <button class="today" title={t("Show what is done")} onclick={() => openSearch("done")}>
            {t("Done today: {n}", { n: doneToday })}
          </button>
        {/if}
      </span>
      {#if syncError}
        <button class="sync-failed" title={runText(syncError)} onclick={openSyncSettings}>
          <TriangleAlert size={13} />{t("Sync failed")}
        </button>
      {/if}
      <span class="hint">{t("Esc hides the popover")}</span>
    </footer>
    <Toast />
  </div>
</div>

<style>
  .stage {
    height: 100vh;
  }
  .stage.preview {
    display: grid;
    place-items: center;
    background: radial-gradient(110% 80% at 18% 8%, #55697a 0, #2e3b47 45%, #1a2128 100%);
  }
  .pop {
    position: relative;
    display: flex;
    flex-direction: column;
    width: 100%;
    height: 100%;
    background: var(--sx-bg);
    color: var(--sx-ink);
  }
  .preview .pop {
    width: 700px;
    height: 680px;
    border: 1px solid var(--sx-line);
    border-radius: var(--sx-radius-l);
    overflow: hidden;
    box-shadow: 0 24px 64px rgba(0, 0, 0, 0.38);
  }
  .preview .pop.wide {
    width: 940px;
  }
  .overlay.elab {
    z-index: 15;
    overflow: hidden;
  }
  .overlay {
    position: absolute;
    top: 0;
    left: 0;
    right: 0;
    bottom: 0;
    z-index: 20;
    background: var(--sx-bg);
    overflow-y: auto;
  }
  .body {
    flex: 1;
    overflow-x: hidden;
    overflow-y: auto;
    min-height: 0;
  }
  .welcome-wrap {
    margin: 8px 16px 4px;
  }
  .today {
    border: 0;
    background: none;
    padding: 0;
    font: inherit;
    color: var(--sx-ink-3);
  }
  .today:hover {
    color: var(--sx-ink-2);
  }
  .empty .today-n {
    font-size: 14px;
    margin-bottom: 18px;
  }
  .quiet {
    margin: 12px 16px;
    font-size: 12.5px;
    color: var(--sx-ink-3);
    text-align: center;
  }
  /* The big moment of the reward (R9): the sentence in the serif, much white around it. No figure. */
  .empty {
    display: grid;
    justify-items: center;
    text-align: center;
    padding: 84px 24px 96px;
    color: var(--sx-ink-2);
  }
  .empty .serif {
    font-family: var(--tq-words);
    font-size: 26px;
    line-height: 1.3;
    margin-bottom: 14px;
  }
  .empty p {
    animation: rise 400ms ease-out;
  }
  /* Finishing (R7): the card glides 24 px to the right and fades; the place stays empty for a moment,
     so "Then" does not jump; the next card rises. With reduced motion it only fades. */
  .glide {
    animation: glide 300ms 180ms ease-in forwards;
  }
  @keyframes glide {
    to {
      transform: translateX(24px);
      opacity: 0;
    }
  }
  .rise {
    animation: rise 250ms ease-out;
  }
  @keyframes rise {
    from {
      transform: translateY(10px);
      opacity: 0;
    }
  }
  .from-right {
    animation: from-right 250ms ease-out;
  }
  @keyframes from-right {
    from {
      transform: translateX(24px);
      opacity: 0;
    }
  }
  @media (prefers-reduced-motion: reduce) {
    .glide {
      animation-name: fade;
    }
    .rise,
    .from-right,
    .empty p {
      animation-name: fade-in;
    }
  }
  @keyframes fade {
    to {
      opacity: 0;
    }
  }
  @keyframes fade-in {
    from {
      opacity: 0;
    }
  }
  .empty p {
    margin: 0;
    max-width: 34ch;
  }
  .empty b {
    color: var(--sx-ink);
  }
  /* Floats over the content like the head, with Qiew's shadow turned upwards (D52). */
  footer {
    display: flex;
    align-items: center;
    gap: 12px;
    height: 30px;
    flex: none;
    padding: 0 14px;
    font-size: 12px;
    color: var(--sx-ink-3);
    position: relative;
    z-index: 4;
    background: var(--sx-bg);
    box-shadow: var(--tq-foot-shadow);
  }
  footer .state {
    display: flex;
    align-items: center;
    gap: 6px;
    flex: 1;
    min-width: 0;
  }
  footer .state.warn {
    color: var(--sx-warn);
  }
  footer .sync-failed {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 2px 6px;
    font: inherit;
    color: var(--sx-warn);
    background: none;
    border: none;
    border-radius: var(--sx-radius-s, 4px);
    cursor: pointer;
  }
  footer .sync-failed:hover {
    background: var(--sx-hover, rgba(127, 127, 127, 0.12));
  }
  /* Section heads small and spaced, as on the phone (D52). */
  .head {
    display: flex;
    align-items: center;
    gap: 7px;
    margin: 10px 16px 4px;
    font-size: 11px;
    font-weight: 700;
    letter-spacing: 1.3px;
    text-transform: uppercase;
    color: var(--sx-ink-2);
  }
  .head .grow {
    flex: 1;
  }
  .head .n {
    font-weight: 500;
    color: var(--sx-ink-3);
  }
</style>
