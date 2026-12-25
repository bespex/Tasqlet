<script lang="ts">
  // The section "Sync" of the settings (Tasqlet-Android T19): without a setup an assistant in steps —
  // storage, place and endpoint (confirmed before any credential, A7), access with connection test
  // (A24), vault with passphrase — and with one the status of the running sync (T21: last round,
  // its error, entries with a conflict copy), the setup and a way to end it.
  import { onDestroy, onMount } from "svelte";
  import {
    syncActivity,
    syncNow,
    syncPair,
    watchChanged,
    watchSyncActivity,
    syncOpenLink,
    syncProviders,
    syncRemove,
    syncResolve,
    syncSave,
    syncStatus,
    syncSuggestPassphrase,
    syncTest,
  } from "../backend";
  import { friendlyError } from "../errors";
  import { currentLang, t } from "../i18n";
  import { ageLabel } from "../format";
  import { accessFields, endpointFields, pick, problemText, runText, saveText, storageText } from "../sync";
  import type {
    Provider,
    ProviderList,
    ResolvedEndpoint,
    SyncActivity,
    SyncSetup,
    SyncStorage,
    SyncTest,
  } from "../types";

  let setup = $state<SyncSetup | null | undefined>(undefined);
  let list = $state<ProviderList | null>(null);
  let problem = $state("");

  type Step = "choose" | "place" | "access" | "vault";
  let step = $state<Step>("choose");
  /** The chosen provider, or "folder". */
  let choice = $state<Provider | "folder" | null>(null);
  let region = $state<string | null>(null);
  let values = $state<Record<string, string>>({});
  let folder = $state("");
  let resolved = $state<ResolvedEndpoint | null>(null);
  let confirmed = $state(false);
  let testing = $state(false);
  let test = $state<SyncTest | null>(null);
  let passphrase = $state("");
  let noted = $state(false);
  let showPassphrase = $state(false);
  let saving = $state(false);
  let removing = $state(false);
  let activity = $state<SyncActivity | null>(null);

  // Pairing another device (T20, A29): a warning first, then the code for two minutes at most; it
  // also goes when the window loses the focus or the section closes.
  const PAIR_SECONDS = 120;
  let pairing = $state<"warn" | "showing" | null>(null);
  let pairSvg = $state("");
  let pairLeft = $state(0);
  let pairTimer: ReturnType<typeof setInterval> | undefined;

  function endPairing() {
    clearInterval(pairTimer);
    pairTimer = undefined;
    pairing = null;
    pairSvg = "";
  }

  async function showPairing() {
    problem = "";
    try {
      pairSvg = await syncPair();
    } catch (e) {
      problem = friendlyError(e);
      endPairing();
      return;
    }
    pairing = "showing";
    pairLeft = PAIR_SECONDS;
    clearInterval(pairTimer);
    pairTimer = setInterval(() => {
      pairLeft -= 1;
      if (pairLeft <= 0) endPairing();
    }, 1000);
  }

  const pairClock = $derived(`${Math.floor(pairLeft / 60)}:${String(pairLeft % 60).padStart(2, "0")}`);
  /** Advances every half minute, so "3 min ago" keeps up. */
  let clock = $state(Date.now());
  const stops: (() => void)[] = [];

  async function refreshActivity() {
    try {
      activity = await syncActivity();
    } catch (e) {
      problem = friendlyError(e);
    }
  }

  async function syncNowClick() {
    try {
      await syncNow();
      await refreshActivity();
    } catch (e) {
      problem = friendlyError(e);
    }
  }

  const lastText = $derived.by(() => {
    if (!activity?.last_ok) return t("not yet");
    return ageLabel(activity.last_ok, new Date(clock));
  });

  const lang = $derived(currentLang());
  const provider = $derived(choice && choice !== "folder" ? choice : null);

  onDestroy(() => {
    endPairing();
    stops.forEach((stop) => stop());
  });

  onMount(async () => {
    const timer = setInterval(() => (clock = Date.now()), 30_000);
    stops.push(() => clearInterval(timer));
    const hide = () => {
      if (pairing === "showing") endPairing();
    };
    window.addEventListener("blur", hide);
    document.addEventListener("visibilitychange", hide);
    stops.push(() => {
      window.removeEventListener("blur", hide);
      document.removeEventListener("visibilitychange", hide);
    });
    stops.push(await watchSyncActivity(refreshActivity));
    stops.push(await watchChanged(refreshActivity));
    void refreshActivity();
    try {
      setup = await syncStatus();
    } catch (e) {
      problem = friendlyError(e);
      setup = null;
    }
    try {
      list = await syncProviders();
    } catch (e) {
      problem = friendlyError(e);
    }
  });

  function start(c: Provider | "folder") {
    choice = c;
    region = null;
    values = {};
    folder = "";
    resolved = null;
    confirmed = false;
    test = null;
    problem = "";
    step = c === "folder" ? "access" : "place";
  }

  function back() {
    problem = "";
    test = null;
    if (step === "vault") step = "access";
    else if (step === "access") step = provider ? "place" : "choose";
    else step = "choose";
  }

  // The endpoint follows region and values; a change takes back the confirmation.
  async function resolve() {
    confirmed = false;
    resolved = null;
    if (!provider) return;
    if (provider.endpoint.regions.length > 0 && !region) return;
    const needed = endpointFields(provider);
    if (needed.some((k) => !values[k]?.trim())) return;
    try {
      resolved = await syncResolve(provider.id, region, values);
      problem = "";
    } catch (e) {
      problem = friendlyError(e);
    }
  }

  function storage(): SyncStorage | null {
    if (choice === "folder") return { kind: "folder", path: folder.trim() };
    if (!provider || !resolved) return null;
    return {
      kind: "s3",
      provider: provider.id,
      endpoint: resolved.endpoint,
      region: resolved.region,
      addressing: resolved.addressing,
      bucket: (values.bucket ?? "").trim(),
      prefix: "",
      access_key_id: (values.access_key_id ?? "").trim(),
    };
  }

  const secret = () => (provider ? (values.secret_access_key ?? "").trim() : null);

  const complete = $derived(
    choice === "folder"
      ? folder.trim() !== ""
      : provider !== null && accessFields(provider).every((f) => (values[f.key] ?? "").trim() !== ""),
  );

  async function runTest() {
    const s = storage();
    if (!s) return;
    testing = true;
    test = null;
    problem = "";
    try {
      test = await syncTest(s, secret());
    } catch (e) {
      problem = friendlyError(e);
    }
    testing = false;
  }

  async function toVault() {
    if (!test?.ok) return;
    passphrase = test.vault ? "" : await syncSuggestPassphrase();
    noted = false;
    problem = "";
    step = "vault";
  }

  async function suggest() {
    passphrase = await syncSuggestPassphrase();
    noted = false;
  }

  async function save() {
    const s = storage();
    if (!s || !test?.ok) return;
    saving = true;
    problem = "";
    try {
      setup = await syncSave(s, secret(), passphrase, !test.vault);
      passphrase = "";
      values = {};
      step = "choose";
    } catch (e) {
      problem = saveText(String(e));
    }
    saving = false;
  }

  async function remove() {
    if (!removing) {
      removing = true;
      return;
    }
    problem = "";
    try {
      await syncRemove();
      setup = null;
    } catch (e) {
      problem = friendlyError(e);
    }
    removing = false;
  }

  const stepLabel = $derived(
    step === "choose"
      ? t("Choose a storage")
      : step === "place"
        ? t("Place")
        : step === "access"
          ? t("Access")
          : t("Passphrase"),
  );
</script>

{#if problem}<p class="problem" role="alert">{problem}</p>{/if}

{#if setup === undefined}
  <p class="hint">{t("Loading …")}</p>
{:else if setup}
  <section class="card">
    <div class="head">
      <h3>{t("Status")}</h3>
      <button onclick={syncNowClick} disabled={activity?.running}>
        {activity?.running ? t("Syncing …") : t("Sync now")}
      </button>
    </div>
    <dl>
      <dt>{t("Last sync")}</dt>
      <dd>{lastText}</dd>
    </dl>
    {#if activity?.error}
      <p class="warn" role="alert">{runText(activity.error.kind)}</p>
      <p class="detail mono">{activity.error.detail}</p>
    {/if}
    {#if activity && activity.conflicts.length > 0}
      <p class="hint">
        {t(
          "Two devices changed these notes at the same time. Both texts are kept, the other one below a line “--- Konflikt vom …”. Merge them and delete that line.",
        )}
      </p>
      <ul class="conflicts">
        {#each activity.conflicts as c (c.id)}<li>{c.title}</li>{/each}
      </ul>
    {/if}
  </section>
  <section class="card">
    <div class="head">
      <h3>{t("Add a device")}</h3>
      {#if !pairing}
        <button onclick={() => (pairing = "warn")}>{t("Show pairing code")}</button>
      {/if}
    </div>
    {#if !pairing}
      <p class="hint">{t("Your phone reads a code from this screen and is set up without typing.")}</p>
    {:else if pairing === "warn"}
      <p class="warn">
        {t(
          "The code holds the access to your storage and the key of your data: whoever photographs it can read everything. Show it only to your own device, where nobody watches.",
        )}
      </p>
      <div class="actions">
        <button onclick={endPairing}>{t("Cancel")}</button>
        <button class="primary" onclick={showPairing}>{t("Show the code")}</button>
      </div>
    {:else}
      <div class="qr">{@html pairSvg}</div>
      <p class="hint">
        {setup.storage.kind === "folder"
          ? t("Scan it in Tasqlet on your phone, then pick the folder your sync program keeps there.")
          : t("Scan it in Tasqlet on your phone.")}
        {t("The code disappears in {time}.", { time: pairClock })}
      </p>
      <div class="actions">
        <button class="primary" onclick={endPairing}>{t("Hide the code")}</button>
      </div>
    {/if}
  </section>
  <section class="card">
    <div class="head">
      <h3>{t("Sync is set up")}</h3>
    </div>
    <dl>
      <dt>{t("Storage")}</dt>
      <dd>{storageText(setup.storage, list?.providers ?? [])}</dd>
      {#if setup.storage.kind === "s3"}
        <dt>{t("Address")}</dt>
        <dd class="mono">{setup.storage.endpoint}</dd>
      {/if}
      <dt>{t("This device")}</dt>
      <dd class="mono">{setup.device}</dd>
    </dl>
    <p class="hint">
      {t("The access key of the storage and the key of your data are in the keyring of this computer.")}
    </p>
    <div class="actions">
      <button class:danger={removing} onclick={remove} onblur={() => (removing = false)}>
        {removing ? t("Really end the sync here?") : t("End sync on this device")}
      </button>
    </div>
    {#if removing}<p class="hint">
        {t("Your entries stay on this computer, and the data in the storage stay for your other devices.")}
      </p>{/if}
  </section>
{:else}
  <p class="hint lead">
    {t(
      "Keep your entries in step across devices over a storage of your own. Everything is encrypted on this computer before it leaves; the storage only sees ciphertext.",
    )}
  </p>
  <ol class="steps" aria-label={t("Steps")}>
    {#each ["choose", "place", "access", "vault"] as s, i (s)}
      {#if s !== "place" || choice !== "folder"}
        <li class:on={step === s}>{i + 1}</li>
      {/if}
    {/each}
    <li class="label">{stepLabel}</li>
  </ol>

  {#if step === "choose"}
    {#if !list}
      <p class="hint">{t("Loading …")}</p>
    {:else}
      {#if list.source !== "fresh"}
        <p class="hint">
          {t("The current provider list could not be fetched; this is the copy of {date}.", { date: list.updated })}
        </p>
      {/if}
      <h3 class="group">{t("Storage at a provider")}</h3>
      <div class="choices">
        {#each list.providers as p (p.id)}
          <button class="choice" onclick={() => start(p)}>
            <span class="name">
              {p.name}{#if p.tested}<span class="badge">{t("Tested")}</span>{/if}
            </span>
            <span class="hint">{pick(p.pricing, lang)}</span>
          </button>
        {/each}
      </div>
      <h3 class="group">{t("Or a folder you already keep in step")}</h3>
      <div class="choices">
        <button class="choice" onclick={() => start("folder")}>
          <span class="name">{t("Own folder")}</span>
          <span class="hint">
            {t("A folder that another program keeps in step: Syncthing, a Nextcloud client, a network share.")}
          </span>
        </button>
      </div>
    {/if}
  {:else if step === "place" && provider}
    <section class="card">
      <h3>{provider.name}</h3>
      <ol class="howto">
        {#each provider.steps[lang] as text, i (i)}<li>{text}</li>{/each}
      </ol>
      <div class="links">
        <button onclick={() => syncOpenLink(provider.links.signup)}>{t("Sign up")} ↗</button>
        {#if provider.links.docs}<button onclick={() => syncOpenLink(provider.links.docs!)}>
            {t("Documentation")} ↗
          </button>{/if}
      </div>
      {#if provider.notes}<p class="hint">{pick(provider.notes, lang)}</p>{/if}
    </section>

    {#if provider.endpoint.regions.length > 0}
      <section class="card">
        <h3>{t("Region")}</h3>
        <div class="wrap" role="group" aria-label={t("Region")}>
          {#each provider.endpoint.regions as r (r.id)}
            <button
              class:on={region === r.id}
              aria-pressed={region === r.id}
              onclick={() => {
                region = r.id;
                void resolve();
              }}
            >
              {r.label}
            </button>
          {/each}
        </div>
        <label class="field other">
          <span>{t("Other region")}</span>
          <input
            value={provider.endpoint.regions.some((r) => r.id === region) ? "" : (region ?? "")}
            oninput={(e) => {
              region = e.currentTarget.value.trim() || null;
              void resolve();
            }}
            placeholder="us-west-001"
            autocomplete="off"
            spellcheck="false"
          />
        </label>
        <p class="hint">{t("The region is part of the bucket's endpoint in the bucket details.")}</p>
      </section>
    {/if}
    {#each provider.fields.filter((f) => endpointFields(provider).includes(f.key)) as f (f.key)}
      <section class="card">
        <label class="field">
          <span>{pick(f.label, lang)}</span>
          <input bind:value={values[f.key]} oninput={() => void resolve()} autocomplete="off" spellcheck="false" />
        </label>
        {#if f.hint}<p class="hint">{pick(f.hint, lang)}</p>{/if}
      </section>
    {/each}

    {#if resolved}
      <section class="card confirm">
        <h3>{t("Address of the storage")}</h3>
        <p class="mono endpoint">{resolved.endpoint}</p>
        <label class="check">
          <input type="checkbox" bind:checked={confirmed} />
          <span>{t("This is the address of my storage. Only then enter the key.")}</span>
        </label>
      </section>
    {/if}
    <div class="actions">
      <button onclick={back}>{t("Back")}</button>
      <button class="primary" disabled={!confirmed} onclick={() => (step = "access")}>{t("Continue")}</button>
    </div>
  {:else if step === "access"}
    <section class="card">
      {#if choice === "folder"}
        <label class="field">
          <span>{t("Folder")}</span>
          <input bind:value={folder} placeholder="/home/…/Sync/Tasqlet" autocomplete="off" spellcheck="false" />
        </label>
        <p class="hint">{t("The folder must exist. Each device sets up the same folder as synced by that program.")}</p>
      {:else if provider}
        <p class="hint mono">{resolved?.endpoint}</p>
        {#each accessFields(provider) as f (f.key)}
          <label class="field">
            <span>{pick(f.label, lang)}</span>
            <input
              type={f.secret ? "password" : "text"}
              bind:value={values[f.key]}
              oninput={() => (test = null)}
              autocomplete="off"
              spellcheck="false"
            />
          </label>
          {#if f.hint}<p class="hint">{pick(f.hint, lang)}</p>{/if}
        {/each}
      {/if}
      <div class="actions">
        <button disabled={!complete || testing} onclick={runTest}>
          {testing ? t("Testing …") : t("Test connection")}
        </button>
      </div>
      {#if test?.ok}
        <p class="good" role="status">
          {test.vault
            ? t("Connection works. This storage already holds Tasqlet data: this device joins them.")
            : t("Connection works: writing, reading, listing and deleting succeeded.")}
        </p>
      {:else if test}
        <p class="warn" role="alert">{problemText(test.kind, test.step)}</p>
        <p class="detail mono">{test.detail}</p>
      {/if}
    </section>
    <div class="actions">
      <button onclick={back}>{t("Back")}</button>
      <button class="primary" disabled={!test?.ok} onclick={toVault}>{t("Continue")}</button>
    </div>
  {:else if step === "vault" && test?.ok}
    <section class="card">
      {#if test.vault}
        <h3>{t("Passphrase of your Tasqlet data")}</h3>
        <p class="hint">{t("Enter the passphrase you chose when setting up the first device.")}</p>
        <label class="field">
          <span>{t("Passphrase")}</span>
          <input
            type={showPassphrase ? "text" : "password"}
            class:mono={showPassphrase}
            bind:value={passphrase}
            autocomplete="off"
            spellcheck="false"
          />
        </label>
        <label class="check">
          <input type="checkbox" bind:checked={showPassphrase} />
          <span>{t("Show passphrase")}</span>
        </label>
      {:else}
        <h3>{t("New passphrase")}</h3>
        <p class="hint">
          {t(
            "It encrypts your entries. Write it down and keep it safe: it is the way back if all your devices are lost. Nobody can reset it.",
          )}
        </p>
        <label class="field">
          <span>{t("Passphrase")}</span>
          <input
            class="mono"
            bind:value={passphrase}
            oninput={() => (noted = false)}
            autocomplete="off"
            spellcheck="false"
          />
        </label>
        <div class="actions left">
          <button onclick={suggest}>{t("Other suggestion")}</button>
        </div>
        <label class="check">
          <input type="checkbox" bind:checked={noted} />
          <span>{t("I have written down the passphrase.")}</span>
        </label>
      {/if}
    </section>
    <div class="actions">
      <button onclick={back}>{t("Back")}</button>
      <button class="primary" disabled={saving || passphrase.trim() === "" || (!test.vault && !noted)} onclick={save}>
        {saving ? t("Saving …") : test.vault ? t("Join") : t("Set up sync")}
      </button>
    </div>
  {/if}
{/if}

<style>
  /* Cards, buttons and hints as in the rest of the settings (SettingsView). */
  .card {
    background: var(--sx-surface);
    border: 1px solid var(--sx-line);
    border-radius: var(--sx-radius-l);
    padding: 14px 16px;
    margin-bottom: 12px;
    box-shadow: var(--sx-shadow-1);
  }
  h3 {
    margin: 0 0 8px;
    font-size: 14px;
  }
  .head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
  }
  .head h3 {
    margin: 0;
  }
  .qr {
    display: flex;
    justify-content: center;
    margin-top: 6px;
  }
  .qr :global(svg) {
    width: 240px;
    height: 240px;
    border-radius: var(--sx-radius-m);
  }
  .conflicts {
    margin: 6px 0 0;
    padding-left: 18px;
    font-size: 13px;
  }
  h3.group {
    margin: 16px 0 8px;
    font-size: 13px;
    color: var(--sx-ink-2);
  }
  .hint {
    margin: 4px 0 0;
    font-size: 12px;
    color: var(--sx-ink-2);
  }
  .lead {
    margin: -6px 0 12px;
  }
  .problem,
  .warn {
    margin: 8px 0 0;
    font-size: 12.5px;
    color: var(--sx-warn, var(--sx-ink));
  }
  .problem {
    margin: 0 0 10px;
  }
  .good {
    margin: 8px 0 0;
    font-size: 12.5px;
    color: var(--sx-ok, var(--sx-ink));
  }
  .detail {
    margin: 4px 0 0;
    font-size: 11.5px;
    color: var(--sx-ink-3);
    word-break: break-word;
  }
  .mono {
    font-family: var(--sx-font-mono, ui-monospace, monospace);
  }
  button {
    font: inherit;
    font-size: 13px;
    font-weight: 550;
    color: var(--sx-ink);
    background: var(--sx-field);
    border: 1px solid var(--sx-line);
    border-radius: var(--sx-radius-m);
    padding: 6px 12px;
  }
  button:hover:not(:disabled) {
    border-color: var(--sx-accent);
  }
  button:disabled {
    opacity: 0.5;
  }
  button.on {
    background: var(--sx-accent-soft);
    color: var(--sx-accent-ink);
    border-color: var(--sx-accent);
    font-weight: 650;
  }
  .primary {
    background: var(--sx-accent);
    border-color: var(--sx-accent);
    color: var(--sx-accent-on, #fff);
  }
  .danger {
    border-color: var(--sx-warn, var(--sx-accent));
    color: var(--sx-warn, var(--sx-ink));
  }
  .steps {
    display: flex;
    align-items: center;
    gap: 6px;
    list-style: none;
    margin: 0 0 12px;
    padding: 0;
  }
  .steps li {
    width: 22px;
    height: 22px;
    border-radius: 50%;
    display: grid;
    place-items: center;
    font-size: 11.5px;
    font-weight: 650;
    background: var(--sx-field);
    color: var(--sx-ink-3);
    border: 1px solid var(--sx-line);
  }
  .steps li.on {
    background: var(--sx-accent-soft);
    color: var(--sx-accent-ink);
    border-color: var(--sx-accent);
  }
  .steps li.label {
    width: auto;
    border: 0;
    background: none;
    border-radius: 0;
    margin-left: 6px;
    font-size: 13px;
    color: var(--sx-ink);
  }
  .choices {
    display: grid;
    gap: 8px;
  }
  .choice {
    display: grid;
    gap: 2px;
    text-align: left;
    padding: 10px 14px;
    background: var(--sx-surface);
    border-radius: var(--sx-radius-l);
  }
  .name {
    display: flex;
    align-items: center;
    gap: 8px;
    font-size: 14px;
  }
  .badge {
    font-size: 11px;
    font-weight: 600;
    padding: 1px 7px;
    border-radius: 999px;
    background: var(--sx-accent-soft);
    color: var(--sx-accent-ink);
  }
  .howto {
    margin: 0;
    padding-left: 20px;
    font-size: 13px;
    display: grid;
    gap: 4px;
  }
  .links,
  .wrap {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    margin-top: 10px;
  }
  .wrap {
    margin-top: 0;
  }
  .field {
    display: grid;
    gap: 4px;
    margin-top: 10px;
    font-size: 13px;
  }
  .field:first-child {
    margin-top: 0;
  }
  .field.other {
    grid-template-columns: max-content minmax(0, 14em);
    align-items: center;
    gap: 10px;
  }
  input:not([type="checkbox"]) {
    font: inherit;
    font-size: 13px;
    color: var(--sx-ink);
    background: var(--sx-field);
    border: 1px solid var(--sx-line);
    border-radius: var(--sx-radius-m);
    padding: 7px 10px;
  }
  input.mono {
    font-family: var(--sx-font-mono, ui-monospace, monospace);
  }
  input:focus {
    outline: 2px solid var(--sx-accent);
    outline-offset: -1px;
  }
  .check {
    display: flex;
    align-items: center;
    gap: 8px;
    margin-top: 10px;
    font-size: 13px;
    cursor: pointer;
  }
  .endpoint {
    margin: 0;
    font-size: 13px;
    word-break: break-all;
  }
  .actions {
    display: flex;
    justify-content: space-between;
    gap: 8px;
    margin-top: 12px;
  }
  .card .actions {
    justify-content: flex-start;
  }
  .actions.left {
    justify-content: flex-start;
  }
  dl {
    display: grid;
    grid-template-columns: max-content minmax(0, 1fr);
    gap: 6px 14px;
    margin: 10px 0 0;
    font-size: 13px;
  }
  dt {
    color: var(--sx-ink-2);
  }
  dd {
    margin: 0;
    word-break: break-all;
  }
</style>
