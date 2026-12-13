// generated from rosidl_generator_c/resource/idl__struct.h.em
// with input from vision_interfaces:msg/GameState.idl
// generated code does not contain a copyright notice

#ifndef VISION_INTERFACES__MSG__DETAIL__GAME_STATE__STRUCT_H_
#define VISION_INTERFACES__MSG__DETAIL__GAME_STATE__STRUCT_H_

#ifdef __cplusplus
extern "C"
{
#endif

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>


// Constants defined in the message

/// Struct defined in msg/GameState in the package vision_interfaces.
typedef struct vision_interfaces__msg__GameState
{
  int32_t current_robot_quantity;
  int32_t blood_warn_state;
  int32_t game_process;
  float current_state_left_time;
  uint8_t is_success_ourpreempt;
  uint8_t is_success_enemypreempt;
} vision_interfaces__msg__GameState;

// Struct for a sequence of vision_interfaces__msg__GameState.
typedef struct vision_interfaces__msg__GameState__Sequence
{
  vision_interfaces__msg__GameState * data;
  /// The number of valid items in data
  size_t size;
  /// The number of allocated items in data
  size_t capacity;
} vision_interfaces__msg__GameState__Sequence;

#ifdef __cplusplus
}
#endif

#endif  // VISION_INTERFACES__MSG__DETAIL__GAME_STATE__STRUCT_H_
