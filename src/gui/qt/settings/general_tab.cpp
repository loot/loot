/*  LOOT

    A modding utility for Starfield and some Elder Scrolls and Fallout games.

    Copyright (C) 2013-2026 Oliver Hamlet

    This file is part of LOOT.

    LOOT is free software: you can redistribute
    it and/or modify it under the terms of the GNU General Public License
    as published by the Free Software Foundation, either version 3 of
    the License, or (at your option) any later version.

    LOOT is distributed in the hope that it will
    be useful, but WITHOUT ANY WARRANTY; without even the implied warranty of
    MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
    GNU General Public License for more details.

    You should have received a copy of the GNU General Public License
    along with LOOT.  If not, see
    <https://www.gnu.org/licenses/>.
    */

#include "gui/qt/settings/general_tab.h"

#include <fmt/format.h>

#include <QtGui/QGuiApplication>
#include <QtWidgets/QFormLayout>
#include <QtWidgets/QToolTip>
#include <QtWidgets/QVBoxLayout>

#include "gui/qt/helpers.h"
#include "gui/qt/style.h"
#include "gui/string_algorithms.h"
#include "gui/translate.h"

namespace {
using loot::DARK_THEME_SUFFIX;
using loot::LIGHT_THEME_SUFFIX;
using loot::translate;

std::string getThemeLabel(const std::string& theme) {
  if (loot::str::endsWith(theme, DARK_THEME_SUFFIX)) {
    const auto name = theme.substr(0, theme.size() - DARK_THEME_SUFFIX.size());
    return fmt::format(translate("{0} (Dark)"), name);
  }

  if (loot::str::endsWith(theme, LIGHT_THEME_SUFFIX)) {
    const auto name = theme.substr(0, theme.size() - LIGHT_THEME_SUFFIX.size());
    return fmt::format(translate("{0} (Light)"), name);
  }

  return theme;
}
}

namespace loot {
GeneralTab::GeneralTab(QWidget* parent) : QFrame(parent, Qt::Dialog) {
  setupUi();
}

void GeneralTab::initialiseInputs(const GeneralSettings& settings,
                                  const std::vector<GameSettings>& gameSettings,
                                  const std::vector<Language>& languages,
                                  const std::vector<std::string>& themes) {
  while (defaultGameComboBox->count() > 1) {
    defaultGameComboBox->removeItem(1);
  }

  for (const auto& game : gameSettings) {
    defaultGameComboBox->addItem(
        QString::fromStdString(game.getName()),
        QVariant(QString::fromStdString(game.getFolderName())));
  }

  auto gameIndex = defaultGameComboBox->findData(
      QVariant(QString::fromStdString(settings.defaultGame)));
  defaultGameComboBox->setCurrentIndex(gameIndex);

  while (languageComboBox->count() > 0) {
    languageComboBox->removeItem(0);
  }

  for (const auto& language : languages) {
    languageComboBox->addItem(
        QString::fromStdString(language.name),
        QVariant(QString::fromStdString(language.locale)));
  }

  auto languageIndex = languageComboBox->findData(
      QVariant(QString::fromStdString(settings.language)));
  languageComboBox->setCurrentIndex(languageIndex);

  while (themeComboBox->count() > 0) {
    themeComboBox->removeItem(0);
  }

  for (const auto& theme : themes) {
    auto qtTheme = QString::fromStdString(theme);
    auto label = getThemeLabel(theme);

    themeComboBox->addItem(QString::fromStdString(label), QVariant(qtTheme));
  }

  auto themeIndex =
      themeComboBox->findData(QVariant(QString::fromStdString(settings.theme)));
  themeComboBox->setCurrentIndex(themeIndex);

  updateMasterlistCheckbox->setChecked(settings.updateMasterlistBeforeSort);
  checkUpdatesCheckbox->setChecked(settings.enableLootUpdateCheck);
  loggingCheckbox->setChecked(settings.enableDebugLogging);
  useNoSortingChangesDialogCheckbox->setChecked(
      settings.useNoSortingChangesDialog);
  warnOnCaseSensitiveGamePathsCheckbox->setChecked(
      settings.warnOnCaseSensitiveGamePaths);

  preludeSourceInput->setText(QString::fromStdString(settings.preludeSource));
}

GeneralSettings GeneralTab::getInputValues() const {
  GeneralSettings settings;

  settings.defaultGame =
      defaultGameComboBox->currentData().toString().toStdString();
  settings.language = languageComboBox->currentData().toString().toStdString();
  settings.theme = themeComboBox->currentData().toString().toStdString();
  settings.updateMasterlistBeforeSort = updateMasterlistCheckbox->isChecked();
  settings.enableLootUpdateCheck = checkUpdatesCheckbox->isChecked();
  settings.enableDebugLogging = loggingCheckbox->isChecked();
  settings.useNoSortingChangesDialog =
      useNoSortingChangesDialogCheckbox->isChecked();
  settings.warnOnCaseSensitiveGamePaths =
      warnOnCaseSensitiveGamePathsCheckbox->isChecked();
  settings.preludeSource = preludeSourceInput->text().toStdString();

  return settings;
}

bool GeneralTab::areInputValuesValid() const {
  if (preludeSourceInput->text().isEmpty()) {
    QToolTip::showText(preludeSourceInput->mapToGlobal(QPoint(0, 0)),
                       preludeSourceInput->toolTip(),
                       preludeSourceInput);
    return false;
  }

  return true;
}

void GeneralTab::setupUi() {
  defaultGameComboBox->addItem(QString(), QVariant(QString("auto")));

  const auto lineHeight = QFontMetricsF(QGuiApplication::font()).height();
  const auto spacer = new QSpacerItem(0, static_cast<int>(lineHeight));

  auto generalLayout = new QFormLayout(this);

  generalLayout->addRow(defaultGameLabel, defaultGameComboBox);
  generalLayout->addRow(languageLabel, languageComboBox);
  generalLayout->addRow(themeLabel, themeComboBox);
  generalLayout->addRow(updateMasterlistLabel, updateMasterlistCheckbox);
  generalLayout->addRow(checkUpdatesLabel, checkUpdatesCheckbox);
  generalLayout->addRow(loggingLabel, loggingCheckbox);
  generalLayout->addRow(useNoSortingChangesDialogLabel,
                        useNoSortingChangesDialogCheckbox);
  generalLayout->addRow(warnOnCaseSensitiveGamePathsLabel,
                        warnOnCaseSensitiveGamePathsCheckbox);
  generalLayout->addRow(preludeSourceLabel, preludeSourceInput);
  generalLayout->addItem(spacer);
  generalLayout->addRow(descriptionLabel);

  translateUi();
}

void GeneralTab::translateUi() {
  defaultGameLabel->setText(qTranslate("Default Game"));
  languageLabel->setText(qTranslate("Language"));
  themeLabel->setText(qTranslate("Theme"));
  updateMasterlistLabel->setText(
      qTranslate("Update masterlist before sorting"));
  checkUpdatesLabel->setText(qTranslate("Check for LOOT updates on startup"));
  loggingLabel->setText(qTranslate("Enable debug logging"));
  preludeSourceLabel->setText(qTranslate("Masterlist prelude source"));
  useNoSortingChangesDialogLabel->setText(
      qTranslate("Display dialog when sorting makes no changes"));
  warnOnCaseSensitiveGamePathsLabel->setText(qTranslate(
      "Warn if the game's paths are in a case-sensitive filesystem"));

  loggingLabel->setToolTip(
      qTranslate("The output is logged to the LOOTDebugLog.txt file."));

  preludeSourceInput->setToolTip(qTranslate("A prelude source is required."));

  descriptionLabel->setText(
      qTranslate("Language changes will be applied after LOOT is restarted."));

  defaultGameComboBox->setItemText(0, qTranslate("Autodetect"));
}
}
