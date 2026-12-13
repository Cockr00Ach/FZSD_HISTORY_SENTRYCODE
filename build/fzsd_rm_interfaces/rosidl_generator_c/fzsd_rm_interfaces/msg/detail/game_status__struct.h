// NOLINT: This file starts with a BOM since it contain non-ASCII characters
// generated from rosidl_generator_c/resource/idl__struct.h.em
// with input from fzsd_rm_interfaces:msg/GameStatus.idl
// generated code does not contain a copyright notice

#ifndef FZSD_RM_INTERFACES__MSG__DETAIL__GAME_STATUS__STRUCT_H_
#define FZSD_RM_INTERFACES__MSG__DETAIL__GAME_STATUS__STRUCT_H_

#ifdef __cplusplus
extern "C"
{
#endif

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>


// Constants defined in the message

/// Constant 'NOT_START'.
/**
  * constants for game progress
  * 游戏未开始
 */
enum
{
  fzsd_rm_interfaces__msg__GameStatus__NOT_START = 0
};

/// Constant 'PREPARATION'.
/**
  * 准备阶段（机器人自由控制，禁用裁判系统）
 */
enum
{
  fzsd_rm_interfaces__msg__GameStatus__PREPARATION = 1
};

/// Constant 'SELF_CHECKING'.
/**
  * 裁判系统自检阶段（无法控制机器人，并初始化所有裁判系统数据）
 */
enum
{
  fzsd_rm_interfaces__msg__GameStatus__SELF_CHECKING = 2
};

/// Constant 'COUNT_DOWN'.
/**
  * 5秒倒计时阶段（无法控制机器人，启用裁判系统）
 */
enum
{
  fzsd_rm_interfaces__msg__GameStatus__COUNT_DOWN = 3
};

/// Constant 'RUNNING'.
/**
  * 运行阶段（机器人自由控制，启用裁判系统）
 */
enum
{
  fzsd_rm_interfaces__msg__GameStatus__RUNNING = 4
};

/// Constant 'GAME_OVER'.
/**
  * 游戏结束阶段（无法控制机器人，禁用裁判系统）
 */
enum
{
  fzsd_rm_interfaces__msg__GameStatus__GAME_OVER = 5
};

/// Struct defined in msg/GameStatus in the package fzsd_rm_interfaces.
/**
  * msg for referee system (V1.6.4 0x0001)
 */
typedef struct fzsd_rm_interfaces__msg__GameStatus
{
  uint8_t game_progress;
  /// seconds
  int32_t stage_remain_time;
} fzsd_rm_interfaces__msg__GameStatus;

// Struct for a sequence of fzsd_rm_interfaces__msg__GameStatus.
typedef struct fzsd_rm_interfaces__msg__GameStatus__Sequence
{
  fzsd_rm_interfaces__msg__GameStatus * data;
  /// The number of valid items in data
  size_t size;
  /// The number of allocated items in data
  size_t capacity;
} fzsd_rm_interfaces__msg__GameStatus__Sequence;

#ifdef __cplusplus
}
#endif

#endif  // FZSD_RM_INTERFACES__MSG__DETAIL__GAME_STATUS__STRUCT_H_
