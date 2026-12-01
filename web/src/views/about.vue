<script setup lang="ts">
  import { ref, onBeforeMount } from 'vue';
  import { useI18n } from 'vue-i18n';
  import { getSettings, RET } from '@/wnbCom';
  import { useDashboardStore } from '@/store';
  import { Icon } from '@vicons/utils';
  import { CodeOutlined, BugReportOutlined, UpgradeOutlined } from '@vicons/material';

  const { t } = useI18n({
    inheritLocale: true,
    useScope: 'local'
  });

  const GH = 'https://github.com/';
  const REPO = 'aliosa27/taixin-halow-bridge';
  const MAIL = 'aliosa27@aliosa27.me';
  const sources = [
    { k: 'thisProject', r: REPO },
    { k: 'vendorFw', r: 'Taixin-Semiconductor/TXW8301_WNB' },
    { k: 'vendorUi', r: 'Taixin-Semiconductor/hgic-wnb-web' }
  ];

  // Taixin SDK this image was built from, taken from the device's version string
  // "v2.4.1.3-47054 app-1": SDK v2.4.1.3, SVN revision 47054 (the vendor repo's version number).
  const sdkVer = ref('');
  onBeforeMount(async () => {
    const resp = await getSettings(['fwver'], useDashboardStore().authToken);
    const m = resp.state === RET.OK ? /^v([\d.]+)-(\d+)/.exec(resp.settings.fwver || '') : null;
    if (m) sdkVer.value = 'v' + m[1] + ', SVN ' + m[2];
  });
</script>

<template>
  <div class="header">
    <h1>{{t('header')}}</h1>
    <h2>{{t('sub')}}</h2>
  </div>
  <div class="content cards">
    <section class="card">
      <h3><Icon><CodeOutlined /></Icon>{{t('source')}}</h3>
      <dl class="kv">
        <template v-for="s in sources" :key="s.r">
          <dt>{{t(s.k)}}</dt>
          <dd><a :href="GH + s.r" target="_blank" rel="noopener">{{s.r}}</a>
            <span v-if="s.k === 'vendorFw' && sdkVer" class="ver">{{t('builtFrom')}} {{sdkVer}}</span></dd>
        </template>
      </dl>
      <p class="hint">{{t('license')}}</p>
    </section>
    <section class="card">
      <h3><Icon><UpgradeOutlined /></Icon>{{t('updates')}}</h3>
      <dl class="kv">
        <dt>{{t('releases')}}</dt>
        <dd><a :href="GH + REPO + '/releases'" target="_blank" rel="noopener">{{REPO}}/releases</a></dd>
      </dl>
      <p class="hint">{{t('updateHint')}}</p>
    </section>
    <section class="card">
      <h3><Icon><BugReportOutlined /></Icon>{{t('issues')}}</h3>
      <dl class="kv">
        <dt>GitHub</dt>
        <dd><a :href="GH + REPO + '/issues'" target="_blank" rel="noopener">{{REPO}}/issues</a></dd>
        <dt>{{t('email')}}</dt>
        <dd><a :href="'mailto:' + MAIL">{{MAIL}}</a></dd>
      </dl>
      <p class="hint">{{t('issueHint')}}</p>
    </section>
  </div>
</template>

<style scoped>
  .hint { margin: .8rem 0 0; font-size: .82em; color: var(--muted); }
  /* links are long: label above, link below, left-aligned, wrapping inside the card */
  .card { min-width: 0; }
  .kv { grid-template-columns: 1fr; gap: .15rem; }
  .ver { display: block; font-size: .85em; color: var(--muted); }
  .kv dd { text-align: left; margin-bottom: .45rem; min-width: 0; overflow-wrap: anywhere; }
</style>

<i18n lang="json">
  {
    "enUS": {
      "header": "About",
      "sub": "Where this firmware comes from and how to report problems",
      "source": "Source code",
      "thisProject": "This firmware",
      "vendorFw": "Vendor SDK",
      "builtFrom": "This image:",
      "vendorUi": "Vendor web UI",
      "license": "Changes: PolyForm Noncommercial 1.0.0. Built from the Taixin SDK with patches; the web UI is derived from the vendor UI (both Apache-2.0).",
      "updates": "Firmware updates",
      "releases": "Releases",
      "updateHint": "New firmware is published on the releases page. Download the .bin file and install it on the Firmware page.",
      "issues": "Report an issue",
      "email": "Email",
      "issueHint": "Include the firmware version and build date from Status, and the UART log if the device misbehaves at boot."
    }
  }
</i18n>
