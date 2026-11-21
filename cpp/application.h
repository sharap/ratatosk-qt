// Единственный C++ в репозитории: создание QApplication.
//
// Значку в трее на рабочих столах без своей области уведомлений для Qt
// (i3 и подобные) нужен модуль виджетов, а с ним — QApplication вместо
// QGuiApplication. В привязках cxx-qt-lib такого класса нет, а конструктор
// из Rust напрямую не позвать. Логики здесь нет и быть не должно.
#pragma once

#include <memory>

#include <QtWidgets/QApplication>

inline std::unique_ptr<QApplication> ratatoskApplicationNew() {
  // Qt хранит ссылку на argc и указатели argv до конца работы приложения.
  static int argc = 1;
  static char name[] = "ratatosk-qt";
  static char* argv[] = { name, nullptr };
  return std::make_unique<QApplication>(argc, argv);
}

inline int ratatoskApplicationExec(QApplication&) { return QApplication::exec(); }
