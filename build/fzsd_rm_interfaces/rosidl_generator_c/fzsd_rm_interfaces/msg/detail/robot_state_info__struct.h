// generated from rosidl_generator_c/resource/idl__struct.h.em
// with input from fzsd_rm_interfaces:msg/RobotStateInfo.idl
// generated code does not contain a copyright notice

#ifndef FZSD_RM_INTERFACES__MSG__DETAIL__ROBOT_STATE_INFO__STRUCT_H_
#define FZSD_RM_INTERFACES__MSG__DETAIL__ROBOT_STATE_INFO__STRUCT_H_

#ifdef __cplusplus
extern "C"
{
#endif

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>


// Constants defined in the message

// Include directives for member types
// Member 'header'
#include "std_msgs/msg/detail/header__struct.h"
// Member 'models'
#include "fzsd_rm_interfaces/msg/detail/models__struct.h"

/// Struct defined in msg/RobotStateInfo in the package fzsd_rm_interfaces.
typedef struct fzsd_rm_interfaces__msg__RobotStateInfo
{
  std_msgs__msg__Header header;
  fzsd_rm_interfaces__msg__Models models;
} fzsd_rm_interfaces__msg__RobotStateInfo;

// Struct for a sequence of fzsd_rm_interfaces__msg__RobotStateInfo.
typedef struct fzsd_rm_interfaces__msg__RobotStateInfo__Sequence
{
  fzsd_rm_interfaces__msg__RobotStateInfo * data;
  /// The number of valid items in data
  size_t size;
  /// The number of allocated items in data
  size_t capacity;
} fzsd_rm_interfaces__msg__RobotStateInfo__Sequence;

#ifdef __cplusplus
}
#endif

#endif  // FZSD_RM_INTERFACES__MSG__DETAIL__ROBOT_STATE_INFO__STRUCT_H_
