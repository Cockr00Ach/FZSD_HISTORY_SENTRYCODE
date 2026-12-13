// generated from rosidl_generator_c/resource/idl__functions.h.em
// with input from fzsd_rm_interfaces:msg/RobotStateInfo.idl
// generated code does not contain a copyright notice

#ifndef FZSD_RM_INTERFACES__MSG__DETAIL__ROBOT_STATE_INFO__FUNCTIONS_H_
#define FZSD_RM_INTERFACES__MSG__DETAIL__ROBOT_STATE_INFO__FUNCTIONS_H_

#ifdef __cplusplus
extern "C"
{
#endif

#include <stdbool.h>
#include <stdlib.h>

#include "rosidl_runtime_c/visibility_control.h"
#include "fzsd_rm_interfaces/msg/rosidl_generator_c__visibility_control.h"

#include "fzsd_rm_interfaces/msg/detail/robot_state_info__struct.h"

/// Initialize msg/RobotStateInfo message.
/**
 * If the init function is called twice for the same message without
 * calling fini inbetween previously allocated memory will be leaked.
 * \param[in,out] msg The previously allocated message pointer.
 * Fields without a default value will not be initialized by this function.
 * You might want to call memset(msg, 0, sizeof(
 * fzsd_rm_interfaces__msg__RobotStateInfo
 * )) before or use
 * fzsd_rm_interfaces__msg__RobotStateInfo__create()
 * to allocate and initialize the message.
 * \return true if initialization was successful, otherwise false
 */
ROSIDL_GENERATOR_C_PUBLIC_fzsd_rm_interfaces
bool
fzsd_rm_interfaces__msg__RobotStateInfo__init(fzsd_rm_interfaces__msg__RobotStateInfo * msg);

/// Finalize msg/RobotStateInfo message.
/**
 * \param[in,out] msg The allocated message pointer.
 */
ROSIDL_GENERATOR_C_PUBLIC_fzsd_rm_interfaces
void
fzsd_rm_interfaces__msg__RobotStateInfo__fini(fzsd_rm_interfaces__msg__RobotStateInfo * msg);

/// Create msg/RobotStateInfo message.
/**
 * It allocates the memory for the message, sets the memory to zero, and
 * calls
 * fzsd_rm_interfaces__msg__RobotStateInfo__init().
 * \return The pointer to the initialized message if successful,
 * otherwise NULL
 */
ROSIDL_GENERATOR_C_PUBLIC_fzsd_rm_interfaces
fzsd_rm_interfaces__msg__RobotStateInfo *
fzsd_rm_interfaces__msg__RobotStateInfo__create();

/// Destroy msg/RobotStateInfo message.
/**
 * It calls
 * fzsd_rm_interfaces__msg__RobotStateInfo__fini()
 * and frees the memory of the message.
 * \param[in,out] msg The allocated message pointer.
 */
ROSIDL_GENERATOR_C_PUBLIC_fzsd_rm_interfaces
void
fzsd_rm_interfaces__msg__RobotStateInfo__destroy(fzsd_rm_interfaces__msg__RobotStateInfo * msg);

/// Check for msg/RobotStateInfo message equality.
/**
 * \param[in] lhs The message on the left hand size of the equality operator.
 * \param[in] rhs The message on the right hand size of the equality operator.
 * \return true if messages are equal, otherwise false.
 */
ROSIDL_GENERATOR_C_PUBLIC_fzsd_rm_interfaces
bool
fzsd_rm_interfaces__msg__RobotStateInfo__are_equal(const fzsd_rm_interfaces__msg__RobotStateInfo * lhs, const fzsd_rm_interfaces__msg__RobotStateInfo * rhs);

/// Copy a msg/RobotStateInfo message.
/**
 * This functions performs a deep copy, as opposed to the shallow copy that
 * plain assignment yields.
 *
 * \param[in] input The source message pointer.
 * \param[out] output The target message pointer, which must
 *   have been initialized before calling this function.
 * \return true if successful, or false if either pointer is null
 *   or memory allocation fails.
 */
ROSIDL_GENERATOR_C_PUBLIC_fzsd_rm_interfaces
bool
fzsd_rm_interfaces__msg__RobotStateInfo__copy(
  const fzsd_rm_interfaces__msg__RobotStateInfo * input,
  fzsd_rm_interfaces__msg__RobotStateInfo * output);

/// Initialize array of msg/RobotStateInfo messages.
/**
 * It allocates the memory for the number of elements and calls
 * fzsd_rm_interfaces__msg__RobotStateInfo__init()
 * for each element of the array.
 * \param[in,out] array The allocated array pointer.
 * \param[in] size The size / capacity of the array.
 * \return true if initialization was successful, otherwise false
 * If the array pointer is valid and the size is zero it is guaranteed
 # to return true.
 */
ROSIDL_GENERATOR_C_PUBLIC_fzsd_rm_interfaces
bool
fzsd_rm_interfaces__msg__RobotStateInfo__Sequence__init(fzsd_rm_interfaces__msg__RobotStateInfo__Sequence * array, size_t size);

/// Finalize array of msg/RobotStateInfo messages.
/**
 * It calls
 * fzsd_rm_interfaces__msg__RobotStateInfo__fini()
 * for each element of the array and frees the memory for the number of
 * elements.
 * \param[in,out] array The initialized array pointer.
 */
ROSIDL_GENERATOR_C_PUBLIC_fzsd_rm_interfaces
void
fzsd_rm_interfaces__msg__RobotStateInfo__Sequence__fini(fzsd_rm_interfaces__msg__RobotStateInfo__Sequence * array);

/// Create array of msg/RobotStateInfo messages.
/**
 * It allocates the memory for the array and calls
 * fzsd_rm_interfaces__msg__RobotStateInfo__Sequence__init().
 * \param[in] size The size / capacity of the array.
 * \return The pointer to the initialized array if successful, otherwise NULL
 */
ROSIDL_GENERATOR_C_PUBLIC_fzsd_rm_interfaces
fzsd_rm_interfaces__msg__RobotStateInfo__Sequence *
fzsd_rm_interfaces__msg__RobotStateInfo__Sequence__create(size_t size);

/// Destroy array of msg/RobotStateInfo messages.
/**
 * It calls
 * fzsd_rm_interfaces__msg__RobotStateInfo__Sequence__fini()
 * on the array,
 * and frees the memory of the array.
 * \param[in,out] array The initialized array pointer.
 */
ROSIDL_GENERATOR_C_PUBLIC_fzsd_rm_interfaces
void
fzsd_rm_interfaces__msg__RobotStateInfo__Sequence__destroy(fzsd_rm_interfaces__msg__RobotStateInfo__Sequence * array);

/// Check for msg/RobotStateInfo message array equality.
/**
 * \param[in] lhs The message array on the left hand size of the equality operator.
 * \param[in] rhs The message array on the right hand size of the equality operator.
 * \return true if message arrays are equal in size and content, otherwise false.
 */
ROSIDL_GENERATOR_C_PUBLIC_fzsd_rm_interfaces
bool
fzsd_rm_interfaces__msg__RobotStateInfo__Sequence__are_equal(const fzsd_rm_interfaces__msg__RobotStateInfo__Sequence * lhs, const fzsd_rm_interfaces__msg__RobotStateInfo__Sequence * rhs);

/// Copy an array of msg/RobotStateInfo messages.
/**
 * This functions performs a deep copy, as opposed to the shallow copy that
 * plain assignment yields.
 *
 * \param[in] input The source array pointer.
 * \param[out] output The target array pointer, which must
 *   have been initialized before calling this function.
 * \return true if successful, or false if either pointer
 *   is null or memory allocation fails.
 */
ROSIDL_GENERATOR_C_PUBLIC_fzsd_rm_interfaces
bool
fzsd_rm_interfaces__msg__RobotStateInfo__Sequence__copy(
  const fzsd_rm_interfaces__msg__RobotStateInfo__Sequence * input,
  fzsd_rm_interfaces__msg__RobotStateInfo__Sequence * output);

#ifdef __cplusplus
}
#endif

#endif  // FZSD_RM_INTERFACES__MSG__DETAIL__ROBOT_STATE_INFO__FUNCTIONS_H_
