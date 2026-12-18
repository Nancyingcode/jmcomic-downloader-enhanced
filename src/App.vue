<script setup lang="ts">
import AppContent from './AppContent.vue'
import {
  GlobalThemeOverrides,
  NConfigProvider,
  NMessageProvider,
  NModalProvider,
  NNotificationProvider,
} from 'naive-ui'

const fontFamily =
  '"HarmonyOS Sans SC", "MiSans", "Microsoft YaHei UI", "Microsoft YaHei", "Segoe UI", system-ui, sans-serif'

const themeOverrides: GlobalThemeOverrides = {
  common: {
    primaryColor: '#FF7A00',
    primaryColorHover: '#FF9238',
    primaryColorPressed: '#DD5A00',
    primaryColorSuppl: '#FF9238',
    bodyColor: '#F7F1E8',
    cardColor: '#FFFCF7',
    modalColor: '#FFFCF7',
    popoverColor: '#FFFCF7',
    textColorBase: '#211A13',
    textColor1: '#211A13',
    textColor2: '#4A3F34',
    textColor3: '#817366',
    textColorDisabled: '#C2B7A9',
    placeholderColor: '#A09487',
    borderColor: '#EBE2D5',
    dividerColor: '#EBE2D5',
    borderRadius: '10px',
    borderRadiusSmall: '8px',
    heightMedium: '36px',
    fontFamily,
    fontFamilyMono: '"Cascadia Code", Consolas, monospace',
  },
  Button: {
    paddingSmall: '0 10px',
    paddingMedium: '0 14px',
  },
  Radio: {
    buttonColorActive: '#FF7A00',
    buttonTextColorActive: '#FFF',
  },
  Dropdown: {
    borderRadius: '11px',
    padding: '6px 4px',
    optionColorHover: '#FFF6EC',
    optionTextColorHover: '#B84300',
    optionColorActive: '#FFF6EC',
    optionTextColorActive: '#B84300',
    optionHeightMedium: '30px',
  },
  Checkbox: {
    colorChecked: '#FF7A00',
    checkMarkColor: '#FFFFFF',
  },
  Message: {
    color: '#231C15',
    colorInfo: '#231C15',
    colorSuccess: '#231C15',
    colorError: '#231C15',
    colorWarning: '#231C15',
    colorLoading: '#231C15',
    textColor: '#FFF9F1',
    textColorInfo: '#FFF9F1',
    textColorSuccess: '#FFF9F1',
    textColorError: '#FFF9F1',
    textColorWarning: '#FFF9F1',
    textColorLoading: '#FFF9F1',
    iconColorInfo: '#3277E0',
    iconColorSuccess: '#1F9E6B',
    iconColorError: '#D84848',
    iconColorWarning: '#CF8F17',
    iconColorLoading: '#FF7A00',
    borderRadius: '11px',
    boxShadow: '0 18px 38px -16px rgba(20, 12, 5, .65)',
  },
}
</script>

<template>
  <n-config-provider :theme-overrides="themeOverrides">
    <n-modal-provider>
      <n-notification-provider placement="bottom-right" :max="3">
        <n-message-provider>
          <app-content />
        </n-message-provider>
      </n-notification-provider>
    </n-modal-provider>
  </n-config-provider>
</template>
