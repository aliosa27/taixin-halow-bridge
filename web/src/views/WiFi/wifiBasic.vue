<script setup lang="ts">
  import { ref, reactive, watch, computed, onBeforeMount, onBeforeUnmount } from 'vue';
  import { useI18n } from 'vue-i18n';
  import { WIFI_MODE, KEY_MGMT, inputValidate, strObj, INPUT_CHECK, SELECT, wifiModeKey } from '@/utils';
  import { loadPageData, getSettings, pairing, RET, type apInfoClass } from '@/wnbCom';
  import { useFormDataStore, useDashboardStore } from '@/store';
  import { logoutIn3s } from '@/router';
  import msgPopupVue from '@/components/msgPopup.vue';
  import WiFiScanPopupVue from '@/components/WiFiScanPopup.vue';
  import saveApplyBtnVue from '@/components/saveApplyBtn.vue';

  const { t } = useI18n({
    inheritLocale: true,
    useScope: 'local'
  });
  const { t: tg } = useI18n({
    useScope: 'global'
  });

  const formDataStore = useFormDataStore();
  const dashboardStore = useDashboardStore();

  const wifiBasicSettingsData =
  ['wifi_mode', 'wifi_wnb', 'wifi_r_wnb', 'wifi_keymgmt', 'wifi_ssid', 'wifi_passwd', 'wifi_r_ssid', 'wifi_r_keymgmt', 'wifi_r_passwd', 'wifi_ap_hide',
   'role_src', 'role_pin'] as const;

  export type wifiBasicSettings = {
    [key in typeof wifiBasicSettingsData[number]]: string;
  }

  const settingReactive = ref<wifiBasicSettings>({} as wifiBasicSettings);

  const popAuthFail = ref<boolean>(false);
  const popLoadFail = ref<boolean>(false);
  const popWiFiScanner = ref<boolean>(false);
  const inputOK = ref<boolean>(true);
  const showInputErrMsg: strObj = reactive({
    ssid: '',
    rssid: '',
    psk: '',
    rpsk: ''
  });

  onBeforeMount(async () => await loadPageData(
    dashboardStore.authToken,
    wifiBasicSettingsData,
    'wifiBasic',
    formDataStore.dataStore,
    settingReactive,
    popLoadFail,
    popAuthFail,
    logoutIn3s
    ));

  const apHide = computed({
    get() {
      if (settingReactive.value.wifi_ap_hide === SELECT.ENABLE)
        return true;
      else
        return false;
    },
    set(newVal) {
      if (newVal === true)
        settingReactive.value.wifi_ap_hide = SELECT.ENABLE;
      else
        settingReactive.value.wifi_ap_hide = SELECT.DISABLE;
    }
  });

  // check for any input err
  watch(settingReactive.value, () => {
    var errs = 0
    switch (inputValidate.isSSID(settingReactive.value.wifi_ssid)) {
    case INPUT_CHECK.OK:
      showInputErrMsg.ssid = '';
      break;
    case INPUT_CHECK.EMPTY:
      showInputErrMsg.ssid = tg('emptyInput');
      errs++;
      break;
    case INPUT_CHECK.INVALID:
      showInputErrMsg.ssid = tg('invalidInput');
      errs++;
      break;
    }
    switch (inputValidate.isPSK(settingReactive.value.wifi_passwd)) {
    case INPUT_CHECK.OK:
      showInputErrMsg.psk = '';
      break;
    case INPUT_CHECK.EMPTY:
      if (settingReactive.value.wifi_keymgmt === KEY_MGMT.PSK || settingReactive.value.wifi_keymgmt === KEY_MGMT.SAE) {
        showInputErrMsg.psk = tg('emptyInput');
        errs++;
      } else {
        showInputErrMsg.psk = '';
      }
      break;
    case INPUT_CHECK.INVALID:
      showInputErrMsg.psk = tg('invalidInput');
      errs++;
      break;
    }
    if (settingReactive.value.wifi_mode === WIFI_MODE.APSTA) {
      switch (inputValidate.isSSID(settingReactive.value.wifi_r_ssid)) {
      case INPUT_CHECK.OK:
        showInputErrMsg.rssid = '';
        break;
      case INPUT_CHECK.EMPTY:
        showInputErrMsg.rssid = tg('emptyInput');
        errs++;
        break;
      case INPUT_CHECK.INVALID:
        showInputErrMsg.rssid = tg('invalidInput');
        errs++;
        break;
      }
      switch (inputValidate.isPSK(settingReactive.value.wifi_r_passwd)) {
      case INPUT_CHECK.OK:
        showInputErrMsg.rpsk = '';
        break;
      case INPUT_CHECK.EMPTY:
        if (settingReactive.value.wifi_r_keymgmt === KEY_MGMT.PSK) {
          showInputErrMsg.rpsk = tg('emptyInput');
          errs++;
        } else {
          showInputErrMsg.rpsk = '';
        }
        break;
      case INPUT_CHECK.INVALID:
        showInputErrMsg.rpsk = tg('invalidInput');
        errs++;
        break;
      }
    }
    inputOK.value = errs === 0;
  });

  function modeChange() {
    // Reset WPA3 encrypt, only supported in STA mode
    if (settingReactive.value.wifi_mode !== WIFI_MODE.STA)
      if (settingReactive.value.wifi_keymgmt === KEY_MGMT.OWE || settingReactive.value.wifi_keymgmt === KEY_MGMT.SAE)
        settingReactive.value.wifi_keymgmt = KEY_MGMT.NONE;
    // Autofill repeater cfg
    if (settingReactive.value.wifi_mode === WIFI_MODE.APSTA) {
      if (settingReactive.value.wifi_r_ssid.length === 0 || settingReactive.value.wifi_r_keymgmt === '0') {
        settingReactive.value.wifi_r_ssid = settingReactive.value.wifi_ssid;
        settingReactive.value.wifi_r_keymgmt = settingReactive.value.wifi_keymgmt;
        if (settingReactive.value.wifi_keymgmt === KEY_MGMT.PSK)
          settingReactive.value.wifi_r_passwd = settingReactive.value.wifi_passwd;
      }
    }
  }

  function scannerSelected(selected: apInfoClass) {
    settingReactive.value.wifi_ssid = selected.ssid;
    if (selected.encrypt === true) {
      settingReactive.value.wifi_keymgmt = KEY_MGMT.PSK;
      settingReactive.value.wifi_passwd = '';
    } else {
      settingReactive.value.wifi_keymgmt = KEY_MGMT.NONE;
    }
  }

  /* ---- Operating mode: side (wifi_mode AP/STA/APSTA) + flavour (wifi_wnb) ---- */
  type modeDef = { id: string, mode: WIFI_MODE, wnb: string };
  const modeDefs: modeDef[] = [
    { id: 'ap', mode: WIFI_MODE.AP, wnb: '0' },
    { id: 'wnbap', mode: WIFI_MODE.AP, wnb: '1' },
    { id: 'sta', mode: WIFI_MODE.STA, wnb: '0' },
    { id: 'wnbsta', mode: WIFI_MODE.STA, wnb: '1' },
    { id: 'apsta', mode: WIFI_MODE.APSTA, wnb: '0' },
    { id: 'wnbrep', mode: WIFI_MODE.APSTA, wnb: '1' }
  ];

  function modeIdOf(mode: string, wnb: string): string {
    if (mode === WIFI_MODE.APSTA) return wnb === '1' ? 'wnbrep' : 'apsta';
    return (wnb === '1' ? 'wnb' : '') + (mode === WIFI_MODE.AP ? 'ap' : 'sta');
  }

  // Repeater hotspot type (firmware extension, repeater builds only)
  const hasRWnb = computed(() => {
    const v = settingReactive.value.wifi_r_wnb;
    return v !== undefined && v !== '';
  });
  const rWnbChanged = computed(() => settingReactive.value.wifi_mode === WIFI_MODE.APSTA && hasRWnb.value &&
    settingReactive.value.wifi_r_wnb !== formDataStore.dataStore.wifiBasic?.wifi_r_wnb);

  const savedMode = computed(() => {
    const saved = formDataStore.dataStore.wifiBasic;
    return saved ? modeIdOf(saved.wifi_mode, saved.wifi_wnb) : '';
  });

  const curMode = computed({
    get() {
      return modeIdOf(settingReactive.value.wifi_mode, settingReactive.value.wifi_wnb);
    },
    set(id: string) {
      const d = modeDefs.find((m) => m.id === id);
      if (!d) return;
      settingReactive.value.wifi_mode = d.mode;
      if (settingReactive.value.wifi_wnb !== undefined && settingReactive.value.wifi_wnb !== '')
        settingReactive.value.wifi_wnb = d.wnb;
      // Picking a tile resets the repeater hotspot to the tile's type; the repeater
      // section can then mix them (firmware apwnbsta / wnbapsta).
      if (hasRWnb.value)
        settingReactive.value.wifi_r_wnb = d.wnb;
      modeChange();
    }
  });

  /* ---- Role pin (firmware extension): role_src 0 use the pin, 1 ignore it, 2 auto;
     role_pin as read at boot: 0 low (STA), 1 high (AP), 2 not connected, 3 not probed ---- */
  const ROLE_SRC = { PIN: '0', SAVED: '1', AUTO: '2' } as const;
  const hasRolePin = computed(() => {
    const p = settingReactive.value.role_pin;
    return p !== undefined && p !== '' && p !== '3';
  });

  const savedRole = computed(() => formDataStore.dataStore.wifiBasic?.role_src);

  // Whether the pin picks the AP/STA side after the next boot. Worked out from the setting and the
  // pin rather than taken from this boot (fixWiFiMode): in Repeater the firmware ignores the pin, so
  // fixWiFiMode is 0 there, but leaving Repeater for AP or STA hands the side back to the pin.
  const pinDecides = computed(() => {
    const src = settingReactive.value.role_src;
    if (!hasRolePin.value) return dashboardStore.deviceConfig.fixWiFiMode;
    return src === ROLE_SRC.PIN || (src === ROLE_SRC.AUTO && settingReactive.value.role_pin !== '2');
  });

  // Pulled down, an unconnected pin reads low: station.
  const pinSide = computed(() => settingReactive.value.role_pin === '1' ? WIFI_MODE.AP : WIFI_MODE.STA);

  const pinStateText = computed(() => {
    switch (settingReactive.value.role_pin) {
    case '0': return t('pinLow');
    case '1': return t('pinHigh');
    default: return t('pinOpen');
    }
  });

  const modeChoices = computed(() => {
    const cfg = dashboardStore.deviceConfig;
    const side = hasRolePin.value ? pinSide.value : formDataStore.dataStore.wifiBasic?.wifi_mode;
    return modeDefs.filter((d) => {
      if (d.wnb === '1' && !cfg.wnbEn) return false;
      if (d.mode === WIFI_MODE.APSTA) return !cfg.noAPSTAmode;   // the firmware ignores the role pin in Repeater
      if (pinDecides.value) return d.mode === side;   // role pin decides the side
      return true;
    });
  });

  // A role change can leave the selected mode out of the choices: keep the flavour, take the pin's side.
  watch(modeChoices, (choices) => {
    if (choices.length === 0 || choices.some((m) => m.id === curMode.value)) return;
    const wnb = settingReactive.value.wifi_wnb;
    curMode.value = (choices.find((m) => m.wnb === wnb) ?? choices[0]).id;
  });

  const showModeSelect = computed(() => modeChoices.value.length > 1);

  const isAPSide = computed(() => settingReactive.value.wifi_mode === WIFI_MODE.AP);

  const showScanner = computed(() => !isAPSide.value);

  const configLabel = computed(() => {
    if (settingReactive.value.wifi_mode === WIFI_MODE.APSTA)
      return t('upstream');
    return isAPSide.value ? t('apCfg') : t('staCfg');
  });

  /* ---- Pairing (firmware extension: pair=1|0, pair_state bit1 = paired) ---- */
  const PAIR_LIMIT_MS = 60000;
  const pairActive = ref<boolean>(false);
  const pairMsg = ref<string>('');
  let pairTimer = 0;
  let pairEnd = 0;

  function pairFinish(msg: string) {
    clearTimeout(pairTimer);
    pairActive.value = false;
    pairMsg.value = msg;
  }

  async function pairPoll() {
    const r = await getSettings(['pair_state'], dashboardStore.authToken);
    if (r.state === RET.AUTH_FAIL) {
      pairFinish('');
      popAuthFail.value = true;
      logoutIn3s();
      return;
    }
    const st = Number(r.settings?.pair_state ?? 0);
    if (r.state === RET.OK && !(st & 2) && Date.now() < pairEnd) {
      pairTimer = window.setTimeout(pairPoll, 2000);
      return;
    }
    await pairing(false, dashboardStore.authToken);   // paired, timed out or lost contact: stop, like releasing the button
    if (st & 2) {
      pairFinish(t('pairOk'));
      // a station takes the access point's SSID and key: show what was saved
      await loadPageData(dashboardStore.authToken, wifiBasicSettingsData, 'wifiBasic',
        formDataStore.dataStore, settingReactive, popLoadFail, popAuthFail, logoutIn3s);
    } else {
      pairFinish(t('pairNone'));
    }
  }

  async function pairToggle() {
    if (pairActive.value) {
      clearTimeout(pairTimer);
      await pairing(false, dashboardStore.authToken);
      pairFinish(t('pairStopped'));
      return;
    }
    const ret = await pairing(true, dashboardStore.authToken);
    if (ret === RET.AUTH_FAIL) {
      popAuthFail.value = true;
      logoutIn3s();
      return;
    }
    if (ret !== RET.OK) {
      pairMsg.value = t('pairFail');
      return;
    }
    pairActive.value = true;
    pairMsg.value = t(isAPSide.value ? 'pairRunning' : 'pairRunningSta');
    pairEnd = Date.now() + PAIR_LIMIT_MS;
    pairTimer = window.setTimeout(pairPoll, 2000);
  }

  onBeforeUnmount(() => {
    if (pairActive.value) {
      clearTimeout(pairTimer);
      pairing(false, dashboardStore.authToken);
    }
  });

</script>

<template>
  <div class="header">
    <h1>{{t('header')}}</h1>
  </div>
  <div class="content">
    <form>
      <fieldset v-if="showModeSelect || hasRolePin">
        <legend>{{t('WiFiMode')}}</legend>
        <div class="ctrl-group" v-if="hasRolePin">
          <label for="rolesrc">{{t('roleSrc')}}</label>
          <select id="rolesrc" v-model="settingReactive.role_src">
            <option :value="ROLE_SRC.PIN">{{t('roleSrcPin')}}</option>
            <option :value="ROLE_SRC.SAVED">{{t('roleSrcSaved')}}</option>
            <option :value="ROLE_SRC.AUTO">{{t('roleSrcAuto')}}</option>
          </select>
          <span class="msg-help">{{pinStateText}}</span>
        </div>
        <template v-if="showModeSelect">
        <p class="intro">{{t('modeIntro')}}</p>
        <div class="modes">
          <label v-for="m in modeChoices" :key="m.id" class="mode" :class="{ sel: curMode === m.id }">
            <input type="radio" name="wifimode" :value="m.id" v-model="curMode" />
            <span>
              <b>{{tg(wifiModeKey(m.mode, m.wnb))}}</b>
              <small>{{t('help_' + m.id)}}</small>
            </span>
          </label>
        </div>
        <p class="note">{{t('compatNote')}}</p>
        </template>
        <p class="note" v-if="pinDecides">{{t('pinNote')}}</p>
        <p class="note warn" v-if="(savedMode && curMode !== savedMode) || rWnbChanged || (savedRole && settingReactive.role_src !== savedRole)">{{t('rebootNote')}}</p>
      </fieldset>
      <fieldset>
        <legend>{{configLabel}}</legend>
        <div class="ctrl-group" v-if="showScanner">
          <label>{{t('WiFiScanner')}}</label>
          <input type="button" :value="t('btnScanner')" @click="popWiFiScanner = true" />
          <span class="msg-help">{{t('scannerHelpMsg')}}</span>
        </div>
        <div class="ctrl-group">
          <label for="ssid">SSID</label>
          <input type="text" id="ssid" v-model.trim="settingReactive.wifi_ssid" />
          <span class="msg-warn">{{showInputErrMsg.ssid}}</span>
        </div>
        <div class="ctrl-group" v-if="isAPSide">
          <label for="hidessid">{{t('hideSSID')}}</label>
          <input type="checkbox" id="hidessid" value="1" v-model="apHide" />
        </div>
        <div class="ctrl-group">
          <label for="keymgmt">{{t('keymgmt')}}</label>
          <select id="keymgmt" v-model="settingReactive.wifi_keymgmt">
            <option :value="KEY_MGMT.PSK">WPA-PSK</option>
            <option :value="KEY_MGMT.NONE">{{t('open')}}</option>
            <template v-if="settingReactive.wifi_mode === WIFI_MODE.STA">
              <option :value="KEY_MGMT.SAE" v-if="dashboardStore.deviceConfig.saeEn">WPA3-SAE</option>
              <option :value="KEY_MGMT.OWE" v-if="dashboardStore.deviceConfig.oweEn">WPA3-OWE</option>
            </template>
          </select>
        </div>
        <div class="ctrl-group" v-if="settingReactive.wifi_keymgmt !== KEY_MGMT.NONE">
          <label for="passphase">{{t('psk')}}</label>
          <input type="text" id="passphase" class="wide" v-model.trim="settingReactive.wifi_passwd" />
          <span class="msg-warn">{{showInputErrMsg.psk}}</span>
          <span class="msg-help">{{t('pskHelp')}}</span>
        </div>
      </fieldset>
      <fieldset>
        <legend>{{t('pairing')}}</legend>
        <p class="intro">{{t('pairIntro')}}</p>
        <div class="ctrl-group">
          <label>{{t('pairing')}}</label>
          <input type="button" :value="pairActive ? t('pairStop') : t('pairStart')" @click="pairToggle" />
          <span class="msg-help">{{pairMsg}}</span>
        </div>
      </fieldset>
      <fieldset v-if="settingReactive.wifi_mode === WIFI_MODE.APSTA">
        <legend>{{t('repeaterCfg')}}</legend>
        <div class="ctrl-group" v-if="hasRWnb && dashboardStore.deviceConfig.wnbEn">
          <label for="rwnb">{{t('rType')}}</label>
          <select id="rwnb" v-model="settingReactive.wifi_r_wnb">
            <option value="0">{{t('rTypeStd')}}</option>
            <option value="1">{{t('rTypeWnb')}}</option>
          </select>
        </div>
        <div class="ctrl-group">
          <label for="rssid">SSID</label>
          <input type="text" id="rssid" v-model.trim="settingReactive.wifi_r_ssid" />
          <span class="msg-warn">{{showInputErrMsg.rssid}}</span>
        </div>
        <div class="ctrl-group">
          <label for="rhidessid">{{t('hideSSID')}}</label>
          <input type="checkbox" id="rhidessid" value="1" v-model="apHide" />
        </div>
        <div class="ctrl-group">
          <label for="rkeymgmt">{{t('keymgmt')}}</label>
          <select id="rkeymgmt" v-model="settingReactive.wifi_r_keymgmt">
            <option :value="KEY_MGMT.PSK">WPA-PSK</option>
            <option :value="KEY_MGMT.NONE">{{t('open')}}</option>
          </select>
        </div>
        <div class="ctrl-group">
          <label for="rssid_passwd">{{t('psk')}}</label>
          <input type="text" id="rssid_passwd" v-model.trim="settingReactive.wifi_r_passwd" />
          <span class="msg-warn">{{showInputErrMsg.rpsk}}</span>
        </div>
      </fieldset>
    </form>
    <saveApplyBtnVue which-settings="wifiBasic" :setting-reactive="settingReactive" :input-checked="inputOK"></saveApplyBtnVue>
  </div>
  <WiFiScanPopupVue v-model:pop="popWiFiScanner" @selected="scannerSelected"></WiFiScanPopupVue>
  <msgPopupVue v-model:pop="popAuthFail" mode="Logout">{{tg('authTMout')}}</msgPopupVue>
  <msgPopupVue v-model:pop="popLoadFail" mode="Alert">{{tg('pageLoadErr')}}</msgPopupVue>
</template>

<style scoped>
  .intro, .note { margin: 0 0 1rem; color: var(--muted); font-size: .9em; }
  .note.warn { color: var(--warn); font-weight: 500; }
  .modes {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: .75rem;
    margin-bottom: 1rem;
  }
  .mode {
    display: flex;
    gap: .6rem;
    align-items: flex-start;
    padding: .8rem .9rem;
    border: 1px solid var(--border);
    border-radius: 10px;
    cursor: pointer;
  }
  .mode.sel { border-color: var(--primary); background: var(--primary-soft); }
  .mode input { margin-top: .2em; }
  .mode b { display: block; }
  .mode small { display: block; color: var(--muted); line-height: 1.4; margin-top: .2rem; }
  @media (max-width: 600px) { .modes { grid-template-columns: 1fr; } }
</style>

<i18n lang="json">
  {
    "enUS": {
      "header": "WiFi",
      "WiFiMode": "Operating mode",
      "modeIntro": "A link needs one access point and one station of the same type: AP with Station, or WNB AP with WNB Station.",
      "compatNote": "Note: for now, the Access Point and Station modes only link Taixin devices running 2.x firmware. Use the WNB modes to connect to devices on legacy 1.6x firmware.",
      "help_ap": "802.11ah (Wi-Fi HaLow) access point. Use on the side connected to your main network. Taixin devices on 2.x firmware in Station mode can join.",
      "help_wnbap": "Access point using Taixin's WNB bridge protocol. Bridges in WNB Station mode can connect, including devices on legacy 1.6x firmware.",
      "help_sta": "802.11ah client. Joins the access point below and bridges this device's Ethernet port onto that network. Works with Taixin access points on 2.x firmware.",
      "help_wnbsta": "Client using Taixin's WNB bridge protocol. Connects to a bridge in WNB Access Point mode, including devices on legacy 1.6x firmware, and can roam between WNB access points.",
      "help_apsta": "Joins an upstream access point and re-broadcasts it as a second access point to extend range.",
      "help_wnbrep": "Joins a WNB access point and re-broadcasts it as a second WNB access point.",
      "rType": "Hotspot type",
      "rTypeStd": "Standard 802.11ah",
      "rTypeWnb": "WNB",
      "pinNote": "The access point / station side is set by the role pin (PA_8) at power-up. Here you can change the protocol type, or switch to or from Repeater, which ignores the pin.",
      "roleSrc": "Role pin",
      "roleSrcPin": "Use the pin",
      "roleSrcSaved": "Ignore the pin",
      "roleSrcAuto": "Auto: use the pin if connected",
      "pinLow": "At power-up the pin read low (station).",
      "pinHigh": "At power-up the pin read high (access point).",
      "pinOpen": "At power-up nothing was connected to the pin (it reads as station).",
      "rebootNote": "Saving a new mode or role pin setting reboots the device (about 20 seconds). If it gets its IP address by DHCP, the address may change.",
      "apCfg": "Access point",
      "staCfg": "Connect to access point",
      "upstream": "Upstream access point",
      "repeaterCfg": "Repeater access point",
      "WiFiScanner": "Find networks",
      "btnScanner": "Scan…",
      "scannerHelpMsg": "Pick an access point from a scan to fill in its SSID.",
      "keymgmt": "Security",
      "open": "Open (no encryption)",
      "psk": "Passphrase or key",
      "pskHelp": "8–32 characters, or the raw key as 64 hex digits. A key set by AT+PSK or by pairing is shown as hex.",
      "hideSSID": "Hide SSID",
      "pairing": "Pairing",
      "pairIntro": "Same as holding the pair button. Start it on the access point first, then on the station, here or with its pair button; started the other way round, pairing fails. The station takes the access point's SSID and key. Stops after 60 seconds.",
      "pairStart": "Start pairing",
      "pairStop": "Stop pairing",
      "pairRunning": "Pairing… now start pairing on the station, here or with its pair button.",
      "pairRunningSta": "Pairing… the access point must already be pairing.",
      "pairOk": "Paired. Settings below were reloaded.",
      "pairNone": "Pairing ended without a peer.",
      "pairStopped": "Pairing stopped.",
      "pairFail": "Could not start pairing."
    }
  }
</i18n>
