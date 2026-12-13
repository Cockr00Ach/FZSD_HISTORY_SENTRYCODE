// generated from rosidl_generator_cpp/resource/idl__struct.hpp.em
// with input from vision_interfaces:msg/GameState.idl
// generated code does not contain a copyright notice

#ifndef VISION_INTERFACES__MSG__DETAIL__GAME_STATE__STRUCT_HPP_
#define VISION_INTERFACES__MSG__DETAIL__GAME_STATE__STRUCT_HPP_

#include <algorithm>
#include <array>
#include <memory>
#include <string>
#include <vector>

#include "rosidl_runtime_cpp/bounded_vector.hpp"
#include "rosidl_runtime_cpp/message_initialization.hpp"


#ifndef _WIN32
# define DEPRECATED__vision_interfaces__msg__GameState __attribute__((deprecated))
#else
# define DEPRECATED__vision_interfaces__msg__GameState __declspec(deprecated)
#endif

namespace vision_interfaces
{

namespace msg
{

// message struct
template<class ContainerAllocator>
struct GameState_
{
  using Type = GameState_<ContainerAllocator>;

  explicit GameState_(rosidl_runtime_cpp::MessageInitialization _init = rosidl_runtime_cpp::MessageInitialization::ALL)
  {
    if (rosidl_runtime_cpp::MessageInitialization::ALL == _init ||
      rosidl_runtime_cpp::MessageInitialization::ZERO == _init)
    {
      this->current_robot_quantity = 0l;
      this->blood_warn_state = 0l;
      this->game_process = 0l;
      this->current_state_left_time = 0.0f;
      this->is_success_ourpreempt = 0;
      this->is_success_enemypreempt = 0;
    }
  }

  explicit GameState_(const ContainerAllocator & _alloc, rosidl_runtime_cpp::MessageInitialization _init = rosidl_runtime_cpp::MessageInitialization::ALL)
  {
    (void)_alloc;
    if (rosidl_runtime_cpp::MessageInitialization::ALL == _init ||
      rosidl_runtime_cpp::MessageInitialization::ZERO == _init)
    {
      this->current_robot_quantity = 0l;
      this->blood_warn_state = 0l;
      this->game_process = 0l;
      this->current_state_left_time = 0.0f;
      this->is_success_ourpreempt = 0;
      this->is_success_enemypreempt = 0;
    }
  }

  // field types and members
  using _current_robot_quantity_type =
    int32_t;
  _current_robot_quantity_type current_robot_quantity;
  using _blood_warn_state_type =
    int32_t;
  _blood_warn_state_type blood_warn_state;
  using _game_process_type =
    int32_t;
  _game_process_type game_process;
  using _current_state_left_time_type =
    float;
  _current_state_left_time_type current_state_left_time;
  using _is_success_ourpreempt_type =
    uint8_t;
  _is_success_ourpreempt_type is_success_ourpreempt;
  using _is_success_enemypreempt_type =
    uint8_t;
  _is_success_enemypreempt_type is_success_enemypreempt;

  // setters for named parameter idiom
  Type & set__current_robot_quantity(
    const int32_t & _arg)
  {
    this->current_robot_quantity = _arg;
    return *this;
  }
  Type & set__blood_warn_state(
    const int32_t & _arg)
  {
    this->blood_warn_state = _arg;
    return *this;
  }
  Type & set__game_process(
    const int32_t & _arg)
  {
    this->game_process = _arg;
    return *this;
  }
  Type & set__current_state_left_time(
    const float & _arg)
  {
    this->current_state_left_time = _arg;
    return *this;
  }
  Type & set__is_success_ourpreempt(
    const uint8_t & _arg)
  {
    this->is_success_ourpreempt = _arg;
    return *this;
  }
  Type & set__is_success_enemypreempt(
    const uint8_t & _arg)
  {
    this->is_success_enemypreempt = _arg;
    return *this;
  }

  // constant declarations

  // pointer types
  using RawPtr =
    vision_interfaces::msg::GameState_<ContainerAllocator> *;
  using ConstRawPtr =
    const vision_interfaces::msg::GameState_<ContainerAllocator> *;
  using SharedPtr =
    std::shared_ptr<vision_interfaces::msg::GameState_<ContainerAllocator>>;
  using ConstSharedPtr =
    std::shared_ptr<vision_interfaces::msg::GameState_<ContainerAllocator> const>;

  template<typename Deleter = std::default_delete<
      vision_interfaces::msg::GameState_<ContainerAllocator>>>
  using UniquePtrWithDeleter =
    std::unique_ptr<vision_interfaces::msg::GameState_<ContainerAllocator>, Deleter>;

  using UniquePtr = UniquePtrWithDeleter<>;

  template<typename Deleter = std::default_delete<
      vision_interfaces::msg::GameState_<ContainerAllocator>>>
  using ConstUniquePtrWithDeleter =
    std::unique_ptr<vision_interfaces::msg::GameState_<ContainerAllocator> const, Deleter>;
  using ConstUniquePtr = ConstUniquePtrWithDeleter<>;

  using WeakPtr =
    std::weak_ptr<vision_interfaces::msg::GameState_<ContainerAllocator>>;
  using ConstWeakPtr =
    std::weak_ptr<vision_interfaces::msg::GameState_<ContainerAllocator> const>;

  // pointer types similar to ROS 1, use SharedPtr / ConstSharedPtr instead
  // NOTE: Can't use 'using' here because GNU C++ can't parse attributes properly
  typedef DEPRECATED__vision_interfaces__msg__GameState
    std::shared_ptr<vision_interfaces::msg::GameState_<ContainerAllocator>>
    Ptr;
  typedef DEPRECATED__vision_interfaces__msg__GameState
    std::shared_ptr<vision_interfaces::msg::GameState_<ContainerAllocator> const>
    ConstPtr;

  // comparison operators
  bool operator==(const GameState_ & other) const
  {
    if (this->current_robot_quantity != other.current_robot_quantity) {
      return false;
    }
    if (this->blood_warn_state != other.blood_warn_state) {
      return false;
    }
    if (this->game_process != other.game_process) {
      return false;
    }
    if (this->current_state_left_time != other.current_state_left_time) {
      return false;
    }
    if (this->is_success_ourpreempt != other.is_success_ourpreempt) {
      return false;
    }
    if (this->is_success_enemypreempt != other.is_success_enemypreempt) {
      return false;
    }
    return true;
  }
  bool operator!=(const GameState_ & other) const
  {
    return !this->operator==(other);
  }
};  // struct GameState_

// alias to use template instance with default allocator
using GameState =
  vision_interfaces::msg::GameState_<std::allocator<void>>;

// constant definitions

}  // namespace msg

}  // namespace vision_interfaces

#endif  // VISION_INTERFACES__MSG__DETAIL__GAME_STATE__STRUCT_HPP_
