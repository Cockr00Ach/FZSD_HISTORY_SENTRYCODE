// generated from rosidl_generator_c/resource/idl__functions.c.em
// with input from vision_interfaces:msg/GameState.idl
// generated code does not contain a copyright notice
#include "vision_interfaces/msg/detail/game_state__functions.h"

#include <assert.h>
#include <stdbool.h>
#include <stdlib.h>
#include <string.h>

#include "rcutils/allocator.h"


bool
vision_interfaces__msg__GameState__init(vision_interfaces__msg__GameState * msg)
{
  if (!msg) {
    return false;
  }
  // current_robot_quantity
  // blood_warn_state
  // game_process
  // current_state_left_time
  // is_success_ourpreempt
  // is_success_enemypreempt
  return true;
}

void
vision_interfaces__msg__GameState__fini(vision_interfaces__msg__GameState * msg)
{
  if (!msg) {
    return;
  }
  // current_robot_quantity
  // blood_warn_state
  // game_process
  // current_state_left_time
  // is_success_ourpreempt
  // is_success_enemypreempt
}

bool
vision_interfaces__msg__GameState__are_equal(const vision_interfaces__msg__GameState * lhs, const vision_interfaces__msg__GameState * rhs)
{
  if (!lhs || !rhs) {
    return false;
  }
  // current_robot_quantity
  if (lhs->current_robot_quantity != rhs->current_robot_quantity) {
    return false;
  }
  // blood_warn_state
  if (lhs->blood_warn_state != rhs->blood_warn_state) {
    return false;
  }
  // game_process
  if (lhs->game_process != rhs->game_process) {
    return false;
  }
  // current_state_left_time
  if (lhs->current_state_left_time != rhs->current_state_left_time) {
    return false;
  }
  // is_success_ourpreempt
  if (lhs->is_success_ourpreempt != rhs->is_success_ourpreempt) {
    return false;
  }
  // is_success_enemypreempt
  if (lhs->is_success_enemypreempt != rhs->is_success_enemypreempt) {
    return false;
  }
  return true;
}

bool
vision_interfaces__msg__GameState__copy(
  const vision_interfaces__msg__GameState * input,
  vision_interfaces__msg__GameState * output)
{
  if (!input || !output) {
    return false;
  }
  // current_robot_quantity
  output->current_robot_quantity = input->current_robot_quantity;
  // blood_warn_state
  output->blood_warn_state = input->blood_warn_state;
  // game_process
  output->game_process = input->game_process;
  // current_state_left_time
  output->current_state_left_time = input->current_state_left_time;
  // is_success_ourpreempt
  output->is_success_ourpreempt = input->is_success_ourpreempt;
  // is_success_enemypreempt
  output->is_success_enemypreempt = input->is_success_enemypreempt;
  return true;
}

vision_interfaces__msg__GameState *
vision_interfaces__msg__GameState__create()
{
  rcutils_allocator_t allocator = rcutils_get_default_allocator();
  vision_interfaces__msg__GameState * msg = (vision_interfaces__msg__GameState *)allocator.allocate(sizeof(vision_interfaces__msg__GameState), allocator.state);
  if (!msg) {
    return NULL;
  }
  memset(msg, 0, sizeof(vision_interfaces__msg__GameState));
  bool success = vision_interfaces__msg__GameState__init(msg);
  if (!success) {
    allocator.deallocate(msg, allocator.state);
    return NULL;
  }
  return msg;
}

void
vision_interfaces__msg__GameState__destroy(vision_interfaces__msg__GameState * msg)
{
  rcutils_allocator_t allocator = rcutils_get_default_allocator();
  if (msg) {
    vision_interfaces__msg__GameState__fini(msg);
  }
  allocator.deallocate(msg, allocator.state);
}


bool
vision_interfaces__msg__GameState__Sequence__init(vision_interfaces__msg__GameState__Sequence * array, size_t size)
{
  if (!array) {
    return false;
  }
  rcutils_allocator_t allocator = rcutils_get_default_allocator();
  vision_interfaces__msg__GameState * data = NULL;

  if (size) {
    data = (vision_interfaces__msg__GameState *)allocator.zero_allocate(size, sizeof(vision_interfaces__msg__GameState), allocator.state);
    if (!data) {
      return false;
    }
    // initialize all array elements
    size_t i;
    for (i = 0; i < size; ++i) {
      bool success = vision_interfaces__msg__GameState__init(&data[i]);
      if (!success) {
        break;
      }
    }
    if (i < size) {
      // if initialization failed finalize the already initialized array elements
      for (; i > 0; --i) {
        vision_interfaces__msg__GameState__fini(&data[i - 1]);
      }
      allocator.deallocate(data, allocator.state);
      return false;
    }
  }
  array->data = data;
  array->size = size;
  array->capacity = size;
  return true;
}

void
vision_interfaces__msg__GameState__Sequence__fini(vision_interfaces__msg__GameState__Sequence * array)
{
  if (!array) {
    return;
  }
  rcutils_allocator_t allocator = rcutils_get_default_allocator();

  if (array->data) {
    // ensure that data and capacity values are consistent
    assert(array->capacity > 0);
    // finalize all array elements
    for (size_t i = 0; i < array->capacity; ++i) {
      vision_interfaces__msg__GameState__fini(&array->data[i]);
    }
    allocator.deallocate(array->data, allocator.state);
    array->data = NULL;
    array->size = 0;
    array->capacity = 0;
  } else {
    // ensure that data, size, and capacity values are consistent
    assert(0 == array->size);
    assert(0 == array->capacity);
  }
}

vision_interfaces__msg__GameState__Sequence *
vision_interfaces__msg__GameState__Sequence__create(size_t size)
{
  rcutils_allocator_t allocator = rcutils_get_default_allocator();
  vision_interfaces__msg__GameState__Sequence * array = (vision_interfaces__msg__GameState__Sequence *)allocator.allocate(sizeof(vision_interfaces__msg__GameState__Sequence), allocator.state);
  if (!array) {
    return NULL;
  }
  bool success = vision_interfaces__msg__GameState__Sequence__init(array, size);
  if (!success) {
    allocator.deallocate(array, allocator.state);
    return NULL;
  }
  return array;
}

void
vision_interfaces__msg__GameState__Sequence__destroy(vision_interfaces__msg__GameState__Sequence * array)
{
  rcutils_allocator_t allocator = rcutils_get_default_allocator();
  if (array) {
    vision_interfaces__msg__GameState__Sequence__fini(array);
  }
  allocator.deallocate(array, allocator.state);
}

bool
vision_interfaces__msg__GameState__Sequence__are_equal(const vision_interfaces__msg__GameState__Sequence * lhs, const vision_interfaces__msg__GameState__Sequence * rhs)
{
  if (!lhs || !rhs) {
    return false;
  }
  if (lhs->size != rhs->size) {
    return false;
  }
  for (size_t i = 0; i < lhs->size; ++i) {
    if (!vision_interfaces__msg__GameState__are_equal(&(lhs->data[i]), &(rhs->data[i]))) {
      return false;
    }
  }
  return true;
}

bool
vision_interfaces__msg__GameState__Sequence__copy(
  const vision_interfaces__msg__GameState__Sequence * input,
  vision_interfaces__msg__GameState__Sequence * output)
{
  if (!input || !output) {
    return false;
  }
  if (output->capacity < input->size) {
    const size_t allocation_size =
      input->size * sizeof(vision_interfaces__msg__GameState);
    rcutils_allocator_t allocator = rcutils_get_default_allocator();
    vision_interfaces__msg__GameState * data =
      (vision_interfaces__msg__GameState *)allocator.reallocate(
      output->data, allocation_size, allocator.state);
    if (!data) {
      return false;
    }
    // If reallocation succeeded, memory may or may not have been moved
    // to fulfill the allocation request, invalidating output->data.
    output->data = data;
    for (size_t i = output->capacity; i < input->size; ++i) {
      if (!vision_interfaces__msg__GameState__init(&output->data[i])) {
        // If initialization of any new item fails, roll back
        // all previously initialized items. Existing items
        // in output are to be left unmodified.
        for (; i-- > output->capacity; ) {
          vision_interfaces__msg__GameState__fini(&output->data[i]);
        }
        return false;
      }
    }
    output->capacity = input->size;
  }
  output->size = input->size;
  for (size_t i = 0; i < input->size; ++i) {
    if (!vision_interfaces__msg__GameState__copy(
        &(input->data[i]), &(output->data[i])))
    {
      return false;
    }
  }
  return true;
}
